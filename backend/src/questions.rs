//! Fixed fingerprint round. Legacy reasoning-question state is never loaded.
use crate::judge::MatchMode;
use gateway_plugin_sdk::{PluginFault, client::HostClient};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Question {
    pub id: String,
    pub name: String,
    pub prompt: String,
    pub expected: String,
    #[serde(rename = "match")]
    pub match_mode: MatchMode,
    pub enabled: bool,
    pub builtin: bool,
}
#[derive(Serialize)]
pub(crate) struct Bank {
    pub version: Option<u64>,
    pub items: Vec<Question>,
}
pub(crate) async fn load(_host: &HostClient) -> Result<Bank, PluginFault> {
    Ok(Bank {
        version: None,
        items: vec![Question {
            id: "fingerprint-v1".into(),
            name: "Dubias 模型指纹（三组采样）".into(),
            prompt: String::new(),
            expected: String::new(),
            match_mode: MatchMode::Exact,
            enabled: true,
            builtin: true,
        }],
    })
}
