use std::str::FromStr;
use solana_sdk::pubkey::Pubkey;
use std::collections::BTreeSet;

#[derive(Clone)]
pub struct EventStackFrame {
    pub program: BTreeSet<Pubkey>,
    pub calls: Vec<Pubkey>,
    pub current_frame: u16, 
    pub return_data: Vec<String>
}

impl EventStackFrame {

    pub fn new() -> Self {

        let calls = Vec::with_capacity(3);
        Self{program: BTreeSet::new(), calls, current_frame: 0, return_data: Vec::with_capacity(10)}
    }
    
    pub fn in_frame(&mut self, log: String) 
    {

        if log.contains("invoke") {
            let log_data = log.replace("Program ", "");
            let log_data = log_data.replace(":", ""); 
            let addr = log_data.split_ascii_whitespace().next();
            if let Ok(addr) = Pubkey::from_str(addr.unwrap()) {    
                self.calls.push(addr); 

                if !self.calls.is_empty() && self.calls.len() < 1 {
                    self.current_frame += 1; 
                }
                // println!("invoke");  
                //println!("calls len: {}", &self.calls.len());  
                           
            }            

        } 
        else if log.contains("success") {      
            let log_data = log.replace("Program ", "");  
            let log_data = log_data.replace(":", "");        
            let addr = log_data.split_ascii_whitespace().next();
            
            if let Ok(addr) = Pubkey::from_str(addr.unwrap()) {
                if &addr == self.calls.last().unwrap() {
                   self.calls.pop().unwrap();
                   if self.current_frame >= 1 {
                        self.current_frame -= 1;
                    }    
                    //println!("return");  
                    //println!("calls len: {}", &self.calls.len());   
                                    
                }
            }

        } else if log.contains("Program data") { 
            let program = self.calls.last().unwrap();
                
            if self.program.contains(&*program) {                
                let log_data = log.replace("Program data: ", "");
                self.return_data.push(log_data);
            }
                 

        }

    }


    pub fn clear(&mut self) {
        self.calls.clear();
        self.return_data.clear();
        self.current_frame = 0;
    }

}