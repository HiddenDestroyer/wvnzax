// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
pub mod address;
pub mod gateway;
pub mod hd;
pub mod rpc;
pub mod tx;

use std::sync::Arc;

use crate::traits::ScrupleGateway;
use crate::types::NodeConnectionConfig;

/// Construct the production `ScrupleGateway` backed by Scruple's HTTP/1.1 JSON-RPC daemon.
pub fn build_gateway(config: NodeConnectionConfig) -> Arc<dyn ScrupleGateway> {
    Arc::new(gateway::RpcScrupleGateway::new(config))
}
