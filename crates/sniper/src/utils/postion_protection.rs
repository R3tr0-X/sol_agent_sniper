use std::fmt::Display;
use arraydeque::ArrayDeque;
use raydium::RaydiumV4Pool;

pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

#[derive(Debug, Clone)]
pub struct PoolUpdate {
    pub timestamp: u128,
}


#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct RaydiumV4Position {
    pub timestamp: u128,
    pub size: f64,
    pub token_held: f64,
    pub entry_price: f64,
    pub current_price: f64,
    pub highest_price: f64,
    pub take_profit: f64,
    pub target_price: f64,
    pub realized_pnl: f64,
    pub unrealized_pnl: f32,
    pub highest_token_pct: f32, 
    pub stop_loss: f32,
}

#[derive(Debug, Default, Clone)]
struct ProtectionConfig {
    hard_stop_loss: f32,   // Hard stop loss percentage
    soft_stop_loss: f32,   // Soft stop loss percentage
    take_profit: f64,      // take profit percentage 
}


#[allow(dead_code)]
#[derive(Default, Clone)]
pub struct RaydiumV4PositionProtector {
    pub pool: RaydiumV4Pool,
    pub position: RaydiumV4Position,   
    price_history: ArrayDeque<(u128, f64), 1000>,
    config: ProtectionConfig,
    metric: RaydiumV4SnipeMetric
}

unsafe impl Send for RaydiumV4PositionProtector {}

impl RaydiumV4PositionProtector {
    pub fn new(pool: RaydiumV4Pool, position: RaydiumV4Position, hard_stop_loss: f32, soft_stop_loss: f32, take_profit: f64) -> Self {
        let config = ProtectionConfig {
            hard_stop_loss,
            soft_stop_loss,
            take_profit,
        };      

        RaydiumV4PositionProtector {
            pool,
            position,
            price_history: ArrayDeque::new(),
            config,
            metric: RaydiumV4SnipeMetric::default(),
        }
    }

    // Update price history and calculate metrics
    fn update_price_history(&mut self, price: f64, timestamp: u128) -> &mut Self {
        self.price_history.push_back((timestamp, price)).unwrap();

         // Update position metrics
        self.position.current_price = price;
        if price > self.position.highest_price {
            self.position.highest_price = price;
        }
           
             
        // Clean old price data in 10 min
        while let Some((time, _)) = self.price_history.front() {
            if time > &(time + 600000) {
                self.price_history.pop_front();
            } else {
                break;
            }
        }

        self
    }

    #[allow(dead_code)]
    pub fn get_current_price(&self) -> f64 {
        let (_, price) = self.price_history.back().unwrap();
        *price
    }

    #[inline(always)]
    pub fn check_positions(&self) -> PositionAction {
        
        // Hard Stop Loss Protection
        if self.position.stop_loss >= self.config.hard_stop_loss {  
            log::info!("hard exit");            
            return PositionAction::EmergencyExit;

        }

        // Reduce Position when market is going against us 
        if self.position.stop_loss >= self.config.soft_stop_loss {     
            if self.position.current_price >= self.position.entry_price  { 

                let position_lamport = self.position.size * LAMPORTS_PER_SOL as f64;
                let zero_for_one = self.pool.is_pc;
                let new_token_out = self.pool.swap(position_lamport as u64, zero_for_one).unwrap() as f64;               
                    
               
            if new_token_out > self.position.token_held  {
                let token_pct = new_token_out / self.position.token_held;

                if token_pct >= self.config.take_profit  {
                    let token_out = new_token_out as f64 * self.config.take_profit;  

                    let sol_out = self.pool.swap(self.position.token_held as u64 - token_out as u64, zero_for_one).unwrap();
                    let sol_out = sol_out as f64 / LAMPORTS_PER_SOL as f64;  


                    log::info!("Reducing Postion: {}", &token_out);
                    log::info!("Remaining in sols: {}", &sol_out);
                    
                       
    
                    return PositionAction::ReducePosition(token_out as u64);                    

                    } else {
                        return  PositionAction::EmergencyExit;
                    }             
                       
                }  else {
                    return  PositionAction::EmergencyExit;
                }         
            }  else {
                return  PositionAction::EmergencyExit;
            }          
    
        } else {
            PositionAction::Hold
        }

    }


    pub fn update_trade_events(&mut self, pool_update: PoolUpdate) {
        
        let timestamp = pool_update.timestamp;

       let zero_one = self.pool.is_pc;
       let current_price = self.pool.get_price(zero_one).unwrap();
       //println!("current_price: {} | sol_amount: {} | side: {} ", &current_price, &sol, &side);
        
       self.update_price_history(current_price, timestamp);
       self.update_single_positions();

    }

    // Update single position
    fn update_single_positions(&mut self) {
        
        let pool = &self.pool;       
        
        RaydiumV4PositionProtector::adjust_stops(&mut self.position, pool);
    }

    // Adjust stops for a position
    #[inline(always)]
    fn adjust_stops(position: &mut RaydiumV4Position, pool: &RaydiumV4Pool) {   

        let position_lamport = position.size * LAMPORTS_PER_SOL as f64;
        let new_token_out = pool.swap(position_lamport as u64, pool.is_pc).unwrap() as f64;
        let sol_out = pool.swap(new_token_out as u64, pool.is_pc).unwrap() as f64;
        let sol_out = sol_out as f64 / LAMPORTS_PER_SOL as f64;
        let token_pct = (new_token_out / position.token_held) as f32;


        if sol_out as f32 > position.unrealized_pnl {
            position.unrealized_pnl = sol_out as f32;
        }
        

        if token_pct < position.highest_token_pct {
            position.stop_loss = position.highest_token_pct - token_pct;      
        } else {
            position.highest_token_pct = token_pct;
        }

        
        
      

    }

    #[allow(dead_code)]
    // Get aggregated position metrics
    pub fn get_aggregate_metrics(&mut self) -> RaydiumV4SnipeMetric {
        let total_size: f32 = self.position.size as f32;
        
        let total_pnl: f32 = (self.position.realized_pnl - self.position.size) as f32;

        let total_unrealized_pnl: f32 = self.position.unrealized_pnl - self.position.size as f32;

        self.metric.total_position_size += total_size;
        self.metric.total_realized_pnl += total_pnl;
        self.metric.total_unrealized_pnl += total_unrealized_pnl;
           
        self.metric.clone()
    }

}

#[allow(dead_code)]
#[derive(Debug, Hash)]
pub enum PositionAction {
    ReducePosition(u64),
    TakeProfit((u64, u64)),
    EmergencyExit,
    Hold,
}

#[derive(Debug, Default, Clone)]
pub struct RaydiumV4SnipeMetric {
    pub total_position_size: f32,
    pub total_realized_pnl: f32,
    pub total_unrealized_pnl: f32,
}

impl Display for RaydiumV4SnipeMetric {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "===================[Aggreagate Metrics]======================\n")?;
        write!(f, "|| {} | {} | {} ||", self.total_position_size, self.total_realized_pnl, self.total_unrealized_pnl)?;
        write!(f, "=========================================================")
    }
}

 



