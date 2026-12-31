use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum XSpecError {
    #[error("硬件信息采集失败: {0}")]
    Collection(String),
    #[error("内部状态锁定失败: {0}")]
    StateLock(String),
}

impl Serialize for XSpecError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
