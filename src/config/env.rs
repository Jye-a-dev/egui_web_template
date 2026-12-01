/// Cấu hình ứng dụng đọc từ biến môi trường lúc biên dịch (`option_env!`).
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_url: &'static str,
    pub api_base_url: &'static str,
    pub port: u16,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let port = option_env!("PORT")
            .and_then(|raw| raw.parse::<u16>().ok())
            .unwrap_or(5000);

        Self {
            app_url: option_env!("APP_URL").unwrap_or("http://localhost:5000"),
            api_base_url: option_env!("API_BASE_URL").unwrap_or("http://localhost:8000/api"),
            port,
        }
    }
}
