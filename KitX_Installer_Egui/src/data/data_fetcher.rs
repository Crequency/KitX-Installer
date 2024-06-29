extern crate reqwest;

pub fn fetch_string(url: String) -> Option<String> {
    tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap().block_on(async {
        let response = reqwest::get(url).await;

        if response.is_err() {
            None
        } else {
            Some(response.unwrap().text().await.unwrap())
        }
    })
}

pub fn fetch_binary(url: String) -> Vec<u8> {
    tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap().block_on(async {
        let response = reqwest::get(url).await;
        response.unwrap().bytes().await.unwrap().to_vec()
    })
}
