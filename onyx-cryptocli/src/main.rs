use std::env;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // Wczytuje .env z katalogu roboczego (np. onyx-cryptocli/), jeśli istnieje
    let _ = dotenvy::dotenv().ok();

    let url = env::var("CRYPTO_API_URL")
        .map_err(|_| "Brak zmiennej CRYPTO_API_URL w .env lub w środowisku")?;

    if url.trim().is_empty() {
        return Err("Zmienna CRYPTO_API_URL jest pusta".into());
    }

    let response = ureq::get(url.trim()).call()?;
    let status = response.status();
    let body = response.into_string()?;

    println!("Status HTTP: {}", status);
    println!("Raw body:\n{}", body);

    Ok(())
}