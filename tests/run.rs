#[cfg(test)]
mod tests {
    use reqwest::Client;
    use wrap::{Foo, Wrapper};

    #[tokio::test]
    async fn test_health() {
        let client = Client::new();
        let resp = client
            .get("http://localhost:7272/healthz")
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
    }

    #[tokio::test]
    async fn test_num() {
        let client = Client::new();
        let resp = client
            .get("http://localhost:7272/num/5")
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
        let num: u32 = resp.json::<u32>().await.unwrap();
        assert_eq!(num, 6);
    }

    #[tokio::test]
    async fn test_word() {
        let client = Client::new();
        let resp = client
            .get("http://localhost:7272/word/hello")
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
        let word: String = resp.json::<String>().await.unwrap();
        assert_eq!(word, "hellohello");
    }

    #[tokio::test]
    async fn test_body() {
        let client = Client::new();
        let foo = Foo {
            id: "test".to_string(),
        };
        let resp = client
            .post("http://localhost:7272/body")
            .json(&foo)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
        let resp_foo: Foo = resp.json::<Foo>().await.unwrap();
        assert_eq!(resp_foo.id, "test");
    }

    #[tokio::test]
    async fn test_wrap() {
        let client = Client::new();
        let resp = client
            .get("http://localhost:7272/wrap/3")
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
        let wrap: Wrapper = resp.json::<Wrapper>().await.unwrap();
        assert_eq!(*wrap, 4);
    }
}
