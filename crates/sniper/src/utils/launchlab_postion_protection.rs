use arraydeque::ArrayDeque;
use crate::launch_lab::LaunchLabPool;
use super::{PositionAction, ProtectionConfig, SnipeMetric, LAMPORTS_PER_SOL};



#[derive(Debug, Clone)]
pub struct LaunchLabTradeEvent {
    pub timestamp: u128,
    pub virtual_base: u64,
    pub virtual_quote: u64,
    pub real_base: u64,
    pub real_quote: u64,
}

#[derive(Debug, Clone, Default)]
pub struct LaunchLabPosition {
    pub size: f64,
    pub token_held: f64,
    pub entry_price: f64,
    pub current_price: f64,
    pub highest_price: f64,
    pub realized_pnl: f64,
    pub unrealized_pnl: f32,
    pub trailing_stop_loss: f32,
}



#[derive(Default, Clone)]
pub struct LaunchLabPositionProtector {
    pub pool: LaunchLabPool,
    pub position: LaunchLabPosition,    // position_id -> Position
    price_history: ArrayDeque<(u128, f64), 1000>,
    config: ProtectionConfig,
    metric: SnipeMetric,
}

unsafe impl Send for LaunchLabPositionProtector  {}

impl LaunchLabPositionProtector {
    pub fn new(pool: LaunchLabPool, position: LaunchLabPosition, trail_stop_loss: f32, fixed_stop_loss: f32, take_profit: f64) -> Self {
        let config = ProtectionConfig {
            trail_stop_loss,
            fixed_stop_loss,
            take_profit,
        };

        

        LaunchLabPositionProtector {
            pool,
            position,
            price_history: ArrayDeque::new(),
            config,
            metric: SnipeMetric::default(),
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


    pub fn get_current_price(&self) -> f64 {
        let (_, price) = self.price_history.back().unwrap();
        *price
    }

    #[inline(always)]
    pub fn check_positions(&mut self) -> PositionAction {
       // Fixed Stop Loss
       let pnl = self.position.unrealized_pnl - 1.0;
       if pnl <= self.config.fixed_stop_loss {  
           return PositionAction::EmergencyExit;
       }

       // Take Profit
       if pnl >= self.config.take_profit as f32 {            
           let sell_token = self.position.token_held * pnl as f64;

           let sol_out = self.pool.swap(sell_token as u64, !self.pool.is_base) as f64;
           let sol_out = sol_out as f64 / LAMPORTS_PER_SOL as f64;

           self.position.size = self.position.size - sol_out;
           self.position.token_held = self.position.token_held - sell_token; 

           return PositionAction::ReducePosition(sell_token as u64)
       }

       // Trailing Stop Loss
       if self.position.trailing_stop_loss <= self.config.trail_stop_loss { 
           return  PositionAction::EmergencyExit;
       }  else {
           return  PositionAction::Hold;
       }
    }


    pub fn update_trade_events(&mut self, trade_event: LaunchLabTradeEvent) {
        
        let timestamp = trade_event.timestamp;
        self.pool.virtual_base = trade_event.virtual_base;
        self.pool.virtual_quote = trade_event.virtual_quote;
        self.pool.real_base = trade_event.real_base;
        self.pool.real_quote = trade_event.real_quote;
    
       let current_price = self.pool.swap(1, !self.pool.is_base) as f64;   
       self.update_price_history(current_price, timestamp);

       let pool = &self.pool;
      LaunchLabPositionProtector::adjust_stops(&mut self.position, pool);

    }

    // Adjust stops for a position
    #[inline(always)]
    fn adjust_stops(position: &mut LaunchLabPosition, pool: &LaunchLabPool) {   

        let position_lamport = position.size * LAMPORTS_PER_SOL as f64;
        let new_sol_out = pool.swap(position.token_held as u64, !pool.is_base) as f64;
        let sol_pct = (new_sol_out as f64 / position_lamport) as f32;

        if sol_pct > position.unrealized_pnl {
            position.unrealized_pnl = sol_pct;
        } else {
            position.trailing_stop_loss = position.unrealized_pnl - sol_pct
        }

    }

    #[allow(dead_code)]
    // Get aggregated position metrics
    pub fn get_aggregate_metrics(&mut self) -> SnipeMetric {
        let total_size: f32 = self.position.size as f32;
        
        let total_pnl: f32 = (self.position.realized_pnl - self.position.size) as f32;

        let total_unrealized_pnl: f32 = self.position.unrealized_pnl - self.position.size as f32;

        self.metric.total_position_size += total_size;
        self.metric.total_realized_pnl += total_pnl;
        self.metric.total_unrealized_pnl += total_unrealized_pnl;
           
        self.metric.clone()
    }

}
