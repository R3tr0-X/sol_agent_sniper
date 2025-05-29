use std::fmt::Display;



pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

#[derive(Debug, Hash)]
pub enum PositionAction {
    ReducePosition(u64),
    EmergencyExit,
    Hold
}

#[derive(Debug, Default, Clone)]
pub struct ProtectionConfig {
    pub trail_stop_loss: f32,   // Hard stop loss percentage
    pub fixed_stop_loss: f32,   // Soft stop loss percentage
    pub take_profit: f64,      // take profit percentage 
}


#[derive(Debug, Default, Clone)]
pub struct SnipeMetric {
    pub total_position_size: f32,
    pub total_realized_pnl: f32,
    pub total_unrealized_pnl: f32,
}

impl Display for SnipeMetric {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "===================[Aggreagate Metrics]======================\n")?;
        write!(f, "|| {} | {} | {} ||", self.total_position_size, self.total_realized_pnl, self.total_unrealized_pnl)?;
        write!(f, "=========================================================")
    }
}