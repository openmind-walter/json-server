fn get_env_var(var_name: &str) -> String {
    //    std::env::var(var_name).unwrap_or_else(|_| panic!("{} must be set", var_name))
    println!("{}", var_name);
    std::env::var(var_name).expect("variable not set")
}

#[derive(Debug, Clone)]
pub struct Config {
    pub server_port: String,
    pub json_dir: String,
    pub allowed_origins: String,
}

impl Config {
    pub fn init() -> Config {
        let server_port = get_env_var("SERVER_PORT");
        let json_dir = get_env_var("JSON_DIR");
        let allowed_origins: String = get_env_var("ALLOWED_ORIGINS");

        Config {
            server_port,
            json_dir,
            allowed_origins,
        }
    }
}
