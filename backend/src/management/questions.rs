use super::response::{ApiError, ApiResult};
use gateway_plugin_sdk::{call::management::ManagementRequest, client::TypedCall};

/// Old clients cannot reinstate reasoning questions.
pub(super) async fn save(_call: TypedCall<ManagementRequest>) -> ApiResult {
    Err(ApiError::invalid(
        "模型指纹使用固定采样协议，不支持编辑题库",
    ))
}
