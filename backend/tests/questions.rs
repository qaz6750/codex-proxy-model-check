use crate::support::{Peer, no_callback};
use serde_json::json;

#[tokio::test]
async fn legacy_question_editor_cannot_change_fingerprint_protocol() {
    let (status, body) = Peer::start()
        .await
        .api(
            "POST",
            "api/questions",
            Some(json!({"items":[]})),
            no_callback,
        )
        .await;
    assert_eq!(status, 400);
    assert_eq!(
        body["error"]["message"],
        "模型指纹使用固定采样协议，不支持编辑题库"
    );
}
