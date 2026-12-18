// Define backend-agnostic trait and capability negotiation
pub trait BitcoinBackend {
    fn connect(&self) -> Result<(), Box<dyn std::error::Error>>;
    fn send_command(&self, command: &str) -> Result<String, Box<dyn std::error::Error>>;
}

pub struct ElectrumBackend;
pub struct EsploraBackend;
pub struct CoreRPCBackend;

impl BitcoinBackend for ElectrumBackend {
    fn connect(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Implement Electrum connection logic
        Ok(())
    }

    fn send_command(&self, command: &str) -> Result<String, Box<dyn std::error::Error>> {
        // Implement Electrum command sending logic
        Ok(String::from("Electrum command response"))
    }
}

impl BitcoinBackend for EsploraBackend {
    fn connect(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Implement Esplora connection logic
        Ok(())
    }

    fn send_command(&self, command: &str) -> Result<String, Box<dyn std::error::Error>> {
        // Implement Esplora command sending logic
        Ok(String::from("Esplora command response"))
    }
}

impl BitcoinBackend for CoreRPCBackend {
    fn connect(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Implement Core RPC connection logic
        Ok(())
    }

    fn send_command(&self, command: &str) -> Result<String, Box<dyn std::error::Error>> {
        // Implement Core RPC command sending logic
        Ok(String::from("Core RPC command response"))
    }
}
