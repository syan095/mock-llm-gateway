use super::types::NewUserResponse;

#[derive(Debug, Clone)]
pub struct User {
    id: u32,
    name: String,
    api_key: String,
    token_balance: u32,
}

impl User {
    pub fn new(id: u32, name: String) -> Self {
        // TODO: Removed timestamp to make hash determinstic for testing
        // let timestamp = SystemTime::now()
        //     .duration_since(UNIX_EPOCH)
        //     .expect("system clock before UNIX epoch")
        //     .as_millis();
        let hash = sha256::digest(format!("{id}{name}"));

        Self {
            id,
            name,
            api_key: format!("api-key-{hash}"),
            token_balance: 0,
        }
    }

    pub fn get_id(&self) -> u32 {
        self.id
    }

    pub fn get_name(&self) -> String {
        self.name.clone()
    }

    pub fn set_api_key(&mut self, api_key: String) {
        self.api_key = api_key;
    }

    pub fn get_api_key(&self) -> String {
        self.api_key.clone()
    }

    pub fn set_token_balance(&mut self, token_balance: u32) {
        self.token_balance = token_balance;
    }

    pub fn get_token_balance(&self) -> u32 {
        self.token_balance
    }

    pub fn info(&self) -> String {
        format!(
            "User ID: {}, Name: {}, API Key: <REDACTED>, Token Balance: {}",
            self.id, self.name, self.token_balance
        )
    }
}

impl Into<NewUserResponse> for User {
    fn into(self) -> NewUserResponse {
        NewUserResponse {
            user_id: self.id,
            name: self.name,
            api_key: self.api_key,
            token_balance: self.token_balance,
        }
    }
}
