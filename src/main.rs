mod infrai_client;
use marketplace_dlq_worker::{decide, BuyerUpdate, Decision, OrderHandoff, SellerAsset};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let queue = std::env::var("INFRAI_QUEUE")?;
    let client = infrai_client::Infrai::from_env()?;
    let order = OrderHandoff { order_id: "order-1001".into(), asset: SellerAsset { sku: "sku-42".into(), quantity: 1 }, buyer: BuyerUpdate { buyer_id: "buyer-7".into(), address: "Shanghai".into() } };
    match decide(order.clone()) {
        Decision::Handoff(valid) => { client.publish(&queue, &valid).await?; println!("published handoff {}", valid.order_id); }
        Decision::DeadLetter(reason) => { client.publish(&queue, &order).await?; println!("dead-lettered: {:?}", reason); }
    }
    let batch = client.consume(&queue, 10, 30).await?;
    println!("queue batch: {}", batch);
    if let Some(items) = batch.get("items").and_then(|v| v.as_array()) {
        for item in items {
            if let Some(message_id) = item.get("message_id").and_then(|v| v.as_str()) {
                client.ack(&queue, message_id).await?;
            }
        }
    }
    Ok(())
}
