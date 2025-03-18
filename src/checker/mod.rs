use std::time::Duration;

use tokio::time;

pub async fn process() {
    loop {
        let _ = time::sleep(Duration::from_secs(30));
    }
}
