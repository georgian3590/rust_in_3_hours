//! # enums2 — State machines with illegal states unrepresentable
//!
//! Reference solution.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Order {
    Draft { items: Vec<String> },
    Pending { items: Vec<String> },
    Paid { items: Vec<String>, tx_id: u64 },
    Shipped { tracking: String },
    Cancelled { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderEvent {
    AddItem(String),
    Submit,
    Pay { tx_id: u64 },
    Ship { tracking: String },
    Cancel(String),
}

impl Order {
    pub fn new() -> Self {
        Order::Draft { items: Vec::new() }
    }

    pub fn apply(self, event: OrderEvent) -> Self {
        match (self, event) {
            (Order::Draft { mut items }, OrderEvent::AddItem(name)) => {
                items.push(name);
                Order::Draft { items }
            }
            (Order::Draft { items }, OrderEvent::Submit) if !items.is_empty() => {
                Order::Pending { items }
            }
            (Order::Pending { items }, OrderEvent::Pay { tx_id }) => {
                Order::Paid { items, tx_id }
            }
            (Order::Paid { .. }, OrderEvent::Ship { tracking }) => Order::Shipped { tracking },
            (Order::Draft { .. } | Order::Pending { .. }, OrderEvent::Cancel(reason)) => {
                Order::Cancelled { reason }
            }
            // Any other transition leaves the state intact.
            (state, _) => state,
        }
    }

    pub fn is_done(&self) -> bool {
        matches!(self, Order::Shipped { .. } | Order::Cancelled { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        let o = Order::new()
            .apply(OrderEvent::AddItem("book".into()))
            .apply(OrderEvent::AddItem("mug".into()))
            .apply(OrderEvent::Submit);
        assert_eq!(
            o,
            Order::Pending {
                items: vec!["book".into(), "mug".into()]
            }
        );
        assert!(!o.is_done());

        let o = o
            .apply(OrderEvent::Pay { tx_id: 99 })
            .apply(OrderEvent::Ship { tracking: "TRK-1".into() });
        assert_eq!(o, Order::Shipped { tracking: "TRK-1".into() });
        assert!(o.is_done());
    }

    #[test]
    fn cannot_submit_empty_draft() {
        let o = Order::new().apply(OrderEvent::Submit);
        assert_eq!(o, Order::Draft { items: vec![] });
    }

    #[test]
    fn invalid_transitions_are_noops() {
        let paid = Order::Paid {
            items: vec!["pen".into()],
            tx_id: 7,
        };
        let still_paid = paid.clone().apply(OrderEvent::Cancel("oops".into()));
        assert_eq!(still_paid, paid);

        let shipped = Order::Shipped { tracking: "X".into() };
        assert_eq!(shipped.clone().apply(OrderEvent::AddItem("y".into())), shipped);
    }

    #[test]
    fn cancel_from_draft_or_pending() {
        let c1 = Order::new().apply(OrderEvent::Cancel("changed mind".into()));
        assert_eq!(c1, Order::Cancelled { reason: "changed mind".into() });
        assert!(c1.is_done());

        let c2 = Order::new()
            .apply(OrderEvent::AddItem("item".into()))
            .apply(OrderEvent::Submit)
            .apply(OrderEvent::Cancel("timeout".into()));
        assert_eq!(c2, Order::Cancelled { reason: "timeout".into() });
    }
}
