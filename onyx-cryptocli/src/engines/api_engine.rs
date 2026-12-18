



pub fn fetch_prices() {
    let API_KEY = "https://api.binance.com/api/v3/ticker/price";
    let response = ureq::get(API_KEY).call().unwrap();
    let data = response.into_string().unwrap();

    println!("{}", data);

}