use clap::Parser;
use colored::*;
use rand::Rng;

/// 🔐 A fast CLI password generator written in Rust
#[derive(Parser, Debug)]
#[command(author = "Roseanne Park", version, about)]
struct Args {
    /// Length of the password
    #[arg(short, long, default_value_t = 16)]
    length: usize,

    /// Number of passwords to generate
    #[arg(short, long, default_value_t = 1)]
    count: u32,

    /// Include uppercase letters (A-Z)
    #[arg(short = 'U', long, default_value_t = true)]
    uppercase: bool,

    /// Include lowercase letters (a-z)
    #[arg(short = 'L', long, default_value_t = true)]
    lowercase: bool,

    /// Include digits (0-9)
    #[arg(short, long, default_value_t = true)]
    digits: bool,

    /// Include special characters (!@#$%^&*)
    #[arg(short, long, default_value_t = true)]
    symbols: bool,

    /// Show password strength rating
    #[arg(short = 'r', long)]
    rating: bool,
}

const UPPERCASE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{}|;:,.<>?";

fn build_charset(args: &Args) -> Vec<u8> {
    let mut charset = Vec::new();
    if args.uppercase { charset.extend_from_slice(UPPERCASE); }
    if args.lowercase { charset.extend_from_slice(LOWERCASE); }
    if args.digits    { charset.extend_from_slice(DIGITS); }
    if args.symbols   { charset.extend_from_slice(SYMBOLS); }
    charset
}

fn generate_password(length: usize, charset: &[u8]) -> String {
    let mut rng = rand::thread_rng();
    (0..length)
        .map(|_| {
            let idx = rng.gen_range(0..charset.len());
            charset[idx] as char
        })
        .collect()
}

fn rate_password(password: &str) -> (&'static str, &'static str) {
    let len = password.len();
    let has_upper = password.chars().any(|c| c.is_uppercase());
    let has_lower = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_alphanumeric());

    let variety = [has_upper, has_lower, has_digit, has_symbol]
        .iter()
        .filter(|&&x| x)
        .count();

    match (len, variety) {
        (l, v) if l >= 20 && v == 4 => ("💪 Very Strong", "bright green"),
        (l, v) if l >= 14 && v >= 3 => ("✅ Strong",      "green"),
        (l, v) if l >= 10 && v >= 2 => ("⚠️  Medium",     "yellow"),
        _                            => ("❌ Weak",        "red"),
    }
}

fn main() {
    let args = Args::parse();

    if !args.uppercase && !args.lowercase && !args.digits && !args.symbols {
        eprintln!("{}", "Error: At least one character set must be enabled.".red());
        std::process::exit(1);
    }

    let charset = build_charset(&args);

    println!("\n{}", "🔐 Password Generator — Rust".bold().cyan());
    println!("{}", "─".repeat(45).dimmed());
    println!(
        "  Length: {}  |  Count: {}  |  Charset size: {}",
        args.length.to_string().yellow(),
        args.count.to_string().yellow(),
        charset.len().to_string().yellow()
    );
    println!("{}\n", "─".repeat(45).dimmed());

    for i in 1..=args.count {
        let password = generate_password(args.length, &charset);

        if args.count > 1 {
            print!("  {}. ", i.to_string().dimmed());
        } else {
            print!("  ");
        }

        println!("{}", password.bold().white());

        if args.rating {
            let (label, _color) = rate_password(&password);
            println!("     Strength: {}", label);
        }
    }

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_length() {
        let charset: Vec<u8> = b"abcdefghijklmnopqrstuvwxyz".to_vec();
        let pw = generate_password(20, &charset);
        assert_eq!(pw.len(), 20);
    }

    #[test]
    fn test_charset_only_lowercase() {
        let charset: Vec<u8> = b"abcdefghijklmnopqrstuvwxyz".to_vec();
        let pw = generate_password(100, &charset);
        assert!(pw.chars().all(|c| c.is_lowercase()));
    }

    #[test]
    fn test_charset_only_digits() {
        let charset: Vec<u8> = b"0123456789".to_vec();
        let pw = generate_password(50, &charset);
        assert!(pw.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn test_rate_weak_password() {
        let (label, _) = rate_password("abc");
        assert!(label.contains("Weak"));
    }

    #[test]
    fn test_rate_strong_password() {
        let (label, _) = rate_password("X7#kLmP!qR2@nVwZ");
        assert!(label.contains("Strong") || label.contains("Very Strong"));
    }
}
