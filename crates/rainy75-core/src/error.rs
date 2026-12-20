use thiserror::Error;

#[derive(Debug, Error)]
pub enum RainyError {
    #[error("未找到 Rainy75 V2 设备（请检查 USB 有线或 2.4G 接收器连接）")]
    DeviceNotFound,

    #[error("设备已断开或会话已失效：{0}")]
    Disconnected(String),

    #[error("2.4G 键盘当前离线或处于休眠状态，请按任意键唤醒后重试")]
    WirelessOffline,

    #[error("HID 通信超时（{0}）")]
    Timeout(String),

    #[error("HID I/O 错误：{0}")]
    Io(String),

    #[error("协议帧格式无效：{0}")]
    InvalidFrame(String),

    #[error("校验和不匹配：期望 0x{expected:04X}，实际 0x{actual:04X}")]
    ChecksumMismatch { expected: u16, actual: u16 },

    #[error("设备拒绝写入（状态码 0x{0:02X}）")]
    WriteRejected(u8),

    #[error("参数无效：{0}")]
    InvalidArgument(String),

    #[error("当前写操作状态未确认，已锁定会话防止误写，请断开重连：{0}")]
    TransportBarrier(String),

    #[error("当前功能仅支持 USB 有线模式")]
    UsbOnly,

    #[error("序列化/反序列化错误：{0}")]
    Serde(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, RainyError>;
