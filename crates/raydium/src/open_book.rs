#![allow(dead_code)]

use anyhow::{format_err, Result};
use arrayref::{array_ref, mut_array_refs};
use enumflags2::BitFlags;
use safe_transmute::{
    to_bytes::{transmute_one_to_bytes, transmute_to_bytes},
    transmute_many_pedantic, transmute_one_pedantic,
};

use bytemuck::{bytes_of, cast_slice_mut, try_cast_slice_mut, try_from_bytes_mut, Pod};
use serum_dex::{error::DexErrorCode, matching::Side, state::{AccountFlag, Event, EventQueue, EventQueueHeader, EventView, Market, MarketState, MarketStateV2, OpenOrders, Queue, ACCOUNT_HEAD_PADDING, ACCOUNT_TAIL_PADDING}};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_program::pubkey::Pubkey;
use solana_sdk::{account::Account, account_info::AccountInfo, program_error::ProgramError};
use std::{
    borrow::Cow, cell::RefMut, convert::{identity, TryFrom}, mem::size_of
};

use crate::constant::MARKET_PROGRAM;
use super::AmmError;


#[derive(Debug, Default, Clone)]
pub struct MarketPubkeys {
    pub market: Pubkey,
    pub req_q: Pubkey,
    pub event_q: Pubkey,
    pub bids: Pubkey,
    pub asks: Pubkey,
    pub coin_vault: Pubkey,
    pub pc_vault: Pubkey,
    pub vault_signer_key: Pubkey,
    pub coin_mint: Pubkey,
    pub pc_mint: Pubkey,
    pub coin_lot_size: u64,
    pub pc_lot_size: u64,
    pub native_pc_total: u64, 
    pub native_coin_total: u64
}

#[inline]
fn gen_vault_signer_seeds<'a>(nonce: &'a u64, market: &'a Pubkey) -> [&'a [u8]; 2] {
    [market.as_ref(), bytes_of(nonce)]
} 

#[inline]
pub fn gen_vault_signer_key(
    nonce: u64,
    market: &Pubkey,
    program_id: &Pubkey,
) -> Result<Pubkey> {
    let seeds = gen_vault_signer_seeds(&nonce, market);
    Ok(Pubkey::create_program_address(&seeds, program_id)?)
}


#[cfg(target_endian = "little")]
fn remove_dex_account_padding<'a>(data: &'a [u8]) -> Result<Cow<'a, [u64]>> {
    use serum_dex::state::{ACCOUNT_HEAD_PADDING, ACCOUNT_TAIL_PADDING};
    let head = &data[..ACCOUNT_HEAD_PADDING.len()];
    if data.len() < ACCOUNT_HEAD_PADDING.len() + ACCOUNT_TAIL_PADDING.len() {
        return Err(format_err!(
            "dex account length {} is too small to contain valid padding",
            data.len()
        ));
    }
    if head != ACCOUNT_HEAD_PADDING {
        return Err(format_err!("dex account head padding mismatch"));
    }
    let tail = &data[data.len() - ACCOUNT_TAIL_PADDING.len()..];
    if tail != ACCOUNT_TAIL_PADDING {
        return Err(format_err!("dex account tail padding mismatch"));
    }
    let inner_data_range = ACCOUNT_HEAD_PADDING.len()..(data.len() - ACCOUNT_TAIL_PADDING.len());
    let inner: &'a [u8] = &data[inner_data_range];
    let words: Cow<'a, [u64]> = match transmute_many_pedantic::<u64>(inner) {
        Ok(word_slice) => Cow::Borrowed(word_slice),
        Err(transmute_error) => {
            let word_vec = transmute_error.copy().map_err(|e| e.without_src())?;
            Cow::Owned(word_vec)
        }
    };
    Ok(words)
}


pub async fn get_queue_data(
   client: &RpcClient,
   market_pubkeys: &mut MarketPubkeys,
   event_queue_addr: Pubkey,
   open_orders: OpenOrders,
   amm_open_addr: &Pubkey,
   event_queue_acc: Option<&Account>,
) -> Result<()> {

   
    let mut event_queue_data  = match event_queue_acc {
        Some(account) => {
            account.clone()
        },
        None => {
            client.get_account(&event_queue_addr).await?
        },
    };



    let event_info = AccountInfo::from((&event_queue_addr, &mut event_queue_data)); 
    let event_queue = load_event_queue_mut(&event_info)?;

    let (native_pc_total, native_coin_total) = calc_exact_vault_in_serum(
        &open_orders, 
        &event_queue, 
        amm_open_addr
    ).unwrap();

    market_pubkeys.native_pc_total = native_pc_total;
    market_pubkeys.native_coin_total = native_coin_total;

    Ok(())
}

#[cfg(target_endian = "little")]
pub async fn get_keys_for_market<'a>(
    client: &RpcClient,
    market: &'a Pubkey,
    amm_open_addr: &'a Pubkey,
    open_acc: Option<&Account>,
    account: Option<&Account>
) -> Result<(MarketPubkeys, OpenOrders, Pubkey)> {
   


    let market_account_data: Vec<u8> = match account {
        Some(account) => {
            account.data.clone()
        },
        None => {
            client.get_account_data(&market).await?
        },
    };

    let open_order_account_data  = match open_acc {
        Some(account) => {
            account
        },
        None => {
            &client.get_account(&amm_open_addr).await?
        },
    }; 

   let open_orders =  load_serum_market_order(
        &MARKET_PROGRAM, 
        &open_order_account_data
    ).unwrap();
  
    let words: Cow<[u64]> = remove_dex_account_padding(&market_account_data)?;
    let market_state: MarketState = {
        let account_flags = Market::account_flags(&market_account_data)?;
        if account_flags.intersects(AccountFlag::Permissioned) {
            //debug!("MarketStateV2");
            let state = transmute_one_pedantic::<MarketStateV2>(transmute_to_bytes(&words))
                .map_err(|e| e.without_src())?;
            state.check_flags(true)?;
            state.inner
        } else {
            //println!("MarketStateV");
            let state = transmute_one_pedantic::<MarketState>(transmute_to_bytes(&words))
                .map_err(|e| e.without_src())?;
            state.check_flags(true)?;
            state
        }
    };
    let vault_signer_key =
        gen_vault_signer_key(market_state.vault_signer_nonce, market, &MARKET_PROGRAM)?;
    assert_eq!(
        transmute_to_bytes(&identity(market_state.own_address)),
        market.as_ref()
    );
    
    let event_q = Pubkey::try_from(transmute_one_to_bytes(&identity(market_state.event_q))).unwrap();

    
    Ok((MarketPubkeys {
        market: *market,
        req_q: Pubkey::try_from(transmute_one_to_bytes(&identity(market_state.req_q))).unwrap(),
        event_q: event_q.clone(),
        bids: Pubkey::try_from(transmute_one_to_bytes(&identity(market_state.bids))).unwrap(),
        asks: Pubkey::try_from(transmute_one_to_bytes(&identity(market_state.asks))).unwrap(),
        coin_vault: Pubkey::try_from(transmute_one_to_bytes(&identity(market_state.coin_vault))).unwrap(),
        pc_vault: Pubkey::try_from(transmute_one_to_bytes(&identity(market_state.pc_vault))).unwrap(),
        vault_signer_key,
        coin_mint: Pubkey::try_from(transmute_one_to_bytes(&identity(market_state.coin_mint))).unwrap(),
        pc_mint: Pubkey::try_from(transmute_one_to_bytes(&identity(market_state.pc_mint))).unwrap(),
        coin_lot_size: market_state.coin_lot_size,
        pc_lot_size: market_state.pc_lot_size,
        native_pc_total: 0,
        native_coin_total: 0,
    }, open_orders, event_q))
}


pub fn load_serum_market_order<'a>(
    market_program: &Pubkey,
    open_orders_acc: &Account,
) -> Result<OpenOrders, ProgramError> {

    let open_orders = open_order_load_checked(
        open_orders_acc,
        market_program
    ).unwrap();
   
    return Ok(
        open_orders.clone(),
    );
}

pub fn calc_exact_vault_in_serum<'a>(
    open_orders: &'a OpenOrders,
    event_queue: &Queue<'a, EventQueueHeader>,
    amm_open_account: &Pubkey,
) -> Result<(u64, u64), AmmError> {
    

    let mut native_pc_total = open_orders.native_pc_total;
    let mut native_coin_total = open_orders.native_coin_total;
           

    for event in event_queue.iter() {
        let owner = convert_u64_array_to_u8_array(event.owner);
        if owner != amm_open_account.to_bytes() {
            continue;
        }            
        // msg!("{:?}", event.as_view().unwrap());
        match event.as_view().unwrap() {
            EventView::Fill {
                side,
                maker,
                native_qty_paid,
                native_qty_received,
                native_fee_or_rebate: _,
                fee_tier: _,
                order_id: _,
                owner: _,
                owner_slot: _,
                client_order_id: _,
            } => {
                match side {
                    Side::Bid if maker => {
                        native_pc_total -= native_qty_paid;
                        native_coin_total += native_qty_received;
                    }
                    Side::Ask if maker => {
                        native_coin_total -= native_qty_paid;
                        native_pc_total += native_qty_received;
                    }
                    _ => (),
                };
            }
            _ => {
                continue;
            }
        }
    }

    Ok((native_pc_total, native_coin_total))
}

pub fn load_event_queue_mut<'a>(queue: &'a AccountInfo) -> Result<EventQueue<'a>> {
        // check_assert_eq!(&queue.key.to_aligned_bytes(), &identity(self.event_q))
        //     .map_err(|_| DexErrorCode::WrongEventQueueAccount)?;
        let (header, buf) = strip_header::<EventQueueHeader, Event>(queue, false)?;
        Ok(Queue::new(header, buf))
}




pub fn strip_header<'a, H: Pod, D: Pod>(
    account: &'a AccountInfo,
    init_allowed: bool,
) -> Result<(RefMut<'a, H>, RefMut<'a, [D]>)>  {

    let mut result = Ok(());
    let (header, inner): (RefMut<'a, [H]>, RefMut<'a, [D]>) =
        RefMut::map_split(account.try_borrow_mut_data()?, |padded_data| {
            let dummy_value: (&mut [H], &mut [D]) = (&mut [], &mut []);
            let padded_data: &mut [u8] = *padded_data;
            let u64_data = match strip_account_padding(padded_data, init_allowed) {
                Ok(u64_data) => u64_data,
                Err(e) => {
                    result = Err(e);
                    return dummy_value;
                }
            };

            let data: &mut [u8] = cast_slice_mut(u64_data);
            let (header_bytes, inner_bytes) = data.split_at_mut(size_of::<H>());
            let header: &mut H;
            let inner: &mut [D];

            header = match try_from_bytes_mut(header_bytes) {
                Ok(h) => h,
                Err(_e) => {
                    result = Err(DexErrorCode::AssertionError.into());
                    return dummy_value;
                }
            };
            inner = remove_slop_mut(inner_bytes);

            (std::slice::from_mut(header), inner)
        });
    result?;
    let header = RefMut::map(header, |s| s.first_mut().unwrap_or_else(|| unreachable!()));
    Ok((header, inner))
}


#[inline]
fn remove_slop_mut<T: Pod>(bytes: &mut [u8]) -> &mut [T] {
    let slop = bytes.len() % size_of::<T>();
    let new_len = bytes.len() - slop;
    cast_slice_mut(&mut bytes[..new_len])
}

#[inline(always)]
pub fn convert_u64_array_to_u8_array(input: [u64; 4]) -> [u8; 32] {
    let mut output = [0u8; 32]; // Initialize the output array

    // Iterate over each u64 in the input array
    for (i, &value) in input.iter().enumerate() {
        // Convert the u64 to bytes
        let bytes = value.to_ne_bytes();
        // Copy the bytes into the correct position in the output array
        output[i * 8..(i + 1) * 8].copy_from_slice(&bytes);
    }

    output
}


#[inline]
pub fn open_order_load_checked(
    orders_account: &Account,
    program_id: &Pubkey
) -> Result<OpenOrders> {

    debug_assert_eq!(&orders_account.owner, program_id);
    let account_data = orders_account.data.clone();
    debug_assert!(account_data.len() >= 12);
    let head = array_ref![account_data, 0, 5];
    let tail = array_ref![account_data, account_data.len() - 7, 7];
    
    debug_assert_eq!(head, ACCOUNT_HEAD_PADDING);
    debug_assert_eq!(tail, ACCOUNT_TAIL_PADDING);

    let state: OpenOrders = *bytemuck::from_bytes(&account_data[5..account_data.len() - 7]);

    

    check_flags(&state)?;
    Ok(state)
}


fn check_flags(state: &OpenOrders) -> Result<()> {
    let flags = BitFlags::from_bits(state.account_flags)
        .map_err(|_| DexErrorCode::InvalidMarketFlags)?;
    let required_flags = AccountFlag::Initialized | AccountFlag::OpenOrders;
    if flags != required_flags {
        Err(DexErrorCode::WrongOrdersAccount)?
    }
    Ok(())
}


fn init_account_padding(data: &mut [u8]) -> Result<&mut [[u8; 8]]> {
    debug_assert!(data.len() >= 12);
    let (head, data, tail) = mut_array_refs![data, 5; ..; 7];
    *head = *ACCOUNT_HEAD_PADDING;
    *tail = *ACCOUNT_TAIL_PADDING;


    Ok(try_cast_slice_mut(data).unwrap())


}

fn check_account_padding(data: &mut [u8]) -> Result<&mut [[u8; 8]]> {
    debug_assert!(data.len() >= 12);
    let (head, data, tail) = mut_array_refs![data, 5; ..; 7];
    debug_assert_eq!(head, ACCOUNT_HEAD_PADDING);
    debug_assert_eq!(tail, ACCOUNT_TAIL_PADDING);

    Ok(try_cast_slice_mut(data).unwrap())
}



fn strip_account_padding(padded_data: &mut [u8], init_allowed: bool) -> Result<&mut [[u8; 8]]> {
    if init_allowed {
        init_account_padding(padded_data)
    } else {
        check_account_padding(padded_data)
    }
}