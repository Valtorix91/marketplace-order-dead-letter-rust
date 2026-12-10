use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SellerAsset { pub sku: String, pub quantity: u32 }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BuyerUpdate { pub buyer_id: String, pub address: String }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrderHandoff { pub order_id: String, pub asset: SellerAsset, pub buyer: BuyerUpdate }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobError { MissingAsset, InvalidBuyer, EmptyOrderId }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision { Handoff(OrderHandoff), DeadLetter(JobError) }

pub fn decide(handoff: OrderHandoff) -> Decision {
    if handoff.order_id.trim().is_empty() { return Decision::DeadLetter(JobError::EmptyOrderId); }
    if handoff.asset.sku.trim().is_empty() || handoff.asset.quantity == 0 { return Decision::DeadLetter(JobError::MissingAsset); }
    if handoff.buyer.buyer_id.trim().is_empty() || handoff.buyer.address.trim().is_empty() { return Decision::DeadLetter(JobError::InvalidBuyer); }
    Decision::Handoff(handoff)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn poison_order_is_sent_to_dead_letter() {
        let order = OrderHandoff { order_id: "o-17".into(), asset: SellerAsset { sku: "sku-9".into(), quantity: 0 }, buyer: BuyerUpdate { buyer_id: "b-2".into(), address: "Shanghai".into() } };
        assert_eq!(decide(order), Decision::DeadLetter(JobError::MissingAsset));
    }
}
