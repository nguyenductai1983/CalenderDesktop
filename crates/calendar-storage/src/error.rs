use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("Lỗi cơ sở dữ liệu SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Lỗi đọc/ghi tệp tin: {0}")]
    Io(#[from] std::io::Error),

    #[error("Lỗi định dạng JSON sao lưu: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Ngày không hợp lệ (định dạng yêu cầu YYYY-MM-DD): {0}")]
    InvalidDate(String),

    #[error("Tiêu đề ghi chú không được để trống")]
    EmptyTitle,

    #[error("Không tìm thấy ghi chú có mã #{0}")]
    NotFound(i64),

    #[error("Không xác định được thư mục lưu trữ dữ liệu trên hệ thống")]
    DataDirUnavailable,
}
