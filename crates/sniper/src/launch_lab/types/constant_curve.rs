use carbon_core::{borsh, CarbonDeserialize};
use num_traits::Zero;
use super::ceil_div_bn;

#[derive(
    CarbonDeserialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash,
)]
pub struct ConstantCurve {
    pub supply: u64,
    pub total_base_sell: u64,
    pub total_quote_fund_raising: u64,
    pub migrate_type: u8,
}
 


// pub fn getPoolPrice({
//     poolInfo,
//     decimalA,
//     decimalB,
//   }: {
//     poolInfo: LaunchpadPoolInfo | PoolBaseAmount;
//     decimalA: number;
//     decimalB: number;
//   }): Decimal {
//     return new Decimal(poolInfo.virtualB.add(poolInfo.realB).toString())
//       .div(poolInfo.virtualA.sub(poolInfo.realA).toString())
//       .mul(10 ** (decimalA - decimalB));
//   }
//   static getPoolEndPrice({
//     supply,
//     totalSell,
//     totalLockedAmount,
//     totalFundRaising,
//     migrateFee,
//     decimalA,
//     decimalB,
//   }: {
//     supply: BN;
//     totalSell: BN;
//     totalLockedAmount: BN;
//     totalFundRaising: BN;
//     migrateFee: BN;
//     decimalA: number;
//     decimalB: number;
//   }): Decimal {
//     return new Decimal(totalFundRaising.sub(migrateFee).toString())
//       .div(supply.sub(totalSell).sub(totalLockedAmount).toString())
//       .mul(10 ** (decimalA - decimalB));
//   }

//   static getPoolEndPriceReal({
//     poolInfo,
//     decimalA,
//     decimalB,
//   }: {
//     poolInfo: LaunchpadPoolInfo;
//     decimalA: number;
//     decimalB: number;
//   }): Decimal {
//     const allSellToken = poolInfo.totalSellA.sub(poolInfo.realA);
//     const buyAllTokenUseB = poolInfo.totalFundRaisingB.sub(poolInfo.realB);

//     return new Decimal(poolInfo.virtualB.add(poolInfo.realB.add(buyAllTokenUseB)).toString())
//       .div(poolInfo.virtualA.sub(poolInfo.realA.add(allSellToken)).toString())
//       .mul(10 ** (decimalA - decimalB));
//   }

//   static getInitParam({
//     supply,
//     totalFundRaising,
//     totalSell,
//     totalLockedAmount,
//     migrateFee,
//   }: {
//     supply: BN;
//     totalSell: BN;
//     totalLockedAmount: BN;
//     totalFundRaising: BN;
//     migrateFee: BN;
//   }): { a: BN; b: BN; c: BN } {
//     if (supply.lte(totalSell)) throw Error("supply need gt total sell");
//     const supplyMinusSellLocked = supply.sub(totalSell).sub(totalLockedAmount);
//     if (supplyMinusSellLocked.lte(new BN(0))) throw Error("supplyMinusSellLocked <= 0");

//     const tfMinusMf = totalFundRaising.sub(migrateFee);
//     if (tfMinusMf.lte(new BN(0))) throw Error("tfMinusMf <= 0");

//     // const migratePriceX64 = tfMinusMf.mul(Q64).div(supplyMinusSellLocked);

//     const numerator = tfMinusMf.mul(totalSell).mul(totalSell).div(supplyMinusSellLocked);
//     const denominator = tfMinusMf.mul(totalSell).div(supplyMinusSellLocked).sub(totalFundRaising);

//     if (denominator.lt(new BN(0))) throw Error("supply/totalSell/totalLockedAmount diff too high");

//     const x0 = numerator.div(denominator);
//     const y0 = totalFundRaising.mul(totalFundRaising).div(denominator);

//     if (x0.lt(new BN(0)) || y0.lt(new BN(0))) throw Error("invalid input 0");

//     return {
//       a: x0,
//       b: y0,
//       c: totalSell,
//     };
//   }

// pub fn buy_exact_in(
//     amount_in: u64, 
//     input_reserve: u64, 
//     output_reserve: u64,
// ) -> u64 {
//     return get_amount_out(
//       amount_in,
//       input_reserve,
//       output_reserve,
//     );
//   }

//   static buyExactOut({ poolInfo, amount }: { poolInfo: LaunchpadPoolInfo | PoolBaseAmount; amount: BN }): BN {
//     return this.getAmountIn({
//       amountOut: amount,
//       inputReserve: poolInfo.virtualB.add(poolInfo.realB),
//       outputReserve: poolInfo.virtualA.sub(poolInfo.realA),
//     });
//   }

//   static sellExactIn({ poolInfo, amount }: { poolInfo: LaunchpadPoolInfo | PoolBaseAmount; amount: BN }): BN {
//     return this.getAmountOut({
//       amountIn: amount,
//       inputReserve: poolInfo.virtualA.sub(poolInfo.realA),
//       outputReserve: poolInfo.virtualB.add(poolInfo.realB),
//     });
//   }

//   static sellExactOut({ poolInfo, amount }: { poolInfo: LaunchpadPoolInfo | PoolBaseAmount; amount: BN }): BN {
//     return this.getAmountIn({
//       amountOut: amount,
//       inputReserve: poolInfo.virtualA.sub(poolInfo.realA),
//       outputReserve: poolInfo.virtualB.add(poolInfo.realB),
//     });
//   }

pub fn get_amount_out(
    amount_in: u64,
    input_reserve: u64,
    output_reserve: u64,
) -> u64 {
    
    let num = amount_in * output_reserve;
    let denom = input_reserve + amount_in;
    return num / denom;
  }

pub fn get_amount_in(
    amount_out: u64,
    input_reserve: u64,
    output_reserve: u64,
) -> u64 {
    let num = input_reserve * amount_out;
    let denom = output_reserve - amount_out;
    let amount_in = ceil_div_bn(num, denom);
    return amount_in;
}
