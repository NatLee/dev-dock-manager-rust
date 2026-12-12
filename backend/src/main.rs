//! Dev-dock-manager Rust API 程式進入點。
//!
//! ；可綁定不同 port（如 8000）或由反向代理分流。
//!
//! 子指令（對應 Django 建立帳號）：
//!   create-user <username> <password> [--email EMAIL] [--staff]
//!   或透過環境變數：CREATE_USER_USERNAME, CREATE_USER_PASSWORD, CREATE_USER_EMAIL, CREATE_USER_STAFF=1

use dev_dock_manager_api::{create_user_cli, run};

fn parse_create_user_args(
    args: &[String],
    env: impl Fn(&str) -> Option<String>,
) -> Option<(String, String, Option<String>, bool)> {
    if args.get(1).map(|s| s.as_str()) != Some("create-user") {
        return None;
    }
    let username = env("CREATE_USER_USERNAME").or_else(|| args.get(2).cloned());
    let password = env("CREATE_USER_PASSWORD").or_else(|| args.get(3).cloned());
    let (Some(username), Some(password)) = (username, password) else {
        let program = args
            .first()
            .map(|s| s.as_str())
            .unwrap_or("dev-dock-manager-api");
        eprintln!(
            "Usage: {} create-user <username> <password> [--email EMAIL] [--staff]",
            program
        );
        eprintln!("   or set env: CREATE_USER_USERNAME, CREATE_USER_PASSWORD, CREATE_USER_EMAIL (optional), CREATE_USER_STAFF=1 (optional)");
        std::process::exit(1);
    };
    let options = args.get(4..).unwrap_or_default();
    let email = env("CREATE_USER_EMAIL").or_else(|| {
        options
            .windows(2)
            .find(|pair| pair[0] == "--email")
            .map(|pair| pair[1].clone())
    });
    let is_staff = env("CREATE_USER_STAFF")
        .is_some_and(|s| s == "1" || s.eq_ignore_ascii_case("true"))
        || options.iter().any(|a| a == "--staff");
    Some((username, password, email, is_staff))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let args: Vec<String> = std::env::args().collect();
    if let Some((username, password, email, is_staff)) =
        parse_create_user_args(&args, |key| std::env::var(key).ok())
    {
        create_user_cli(username, password, email, is_staff).await
    } else {
        run().await
    }
}

#[cfg(test)]
mod tests {
    use super::parse_create_user_args;

    #[test]
    fn create_user_with_only_environment_credentials() {
        let args = ["api", "create-user"].map(String::from);
        let result = parse_create_user_args(&args, |name| match name {
            "CREATE_USER_USERNAME" => Some("alice".into()),
            "CREATE_USER_PASSWORD" => Some("test-password".into()),
            _ => None,
        });
        assert_eq!(
            result,
            Some(("alice".into(), "test-password".into(), None, false))
        );
    }

    #[test]
    fn create_user_with_positional_credentials_and_options() {
        let args = [
            "api",
            "create-user",
            "bob",
            "test-password",
            "--staff",
            "--email",
            "bob@example.org",
        ]
        .map(String::from);
        assert_eq!(
            parse_create_user_args(&args, |_| None),
            Some((
                "bob".into(),
                "test-password".into(),
                Some("bob@example.org".into()),
                true
            ))
        );
    }
}
