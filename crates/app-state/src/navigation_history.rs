use crate::app_state::Selection;

#[derive(Default)]
pub(crate) struct ChatNavigationHistory {
    back: Vec<Selection>,
    forward: Vec<Selection>,
}

impl ChatNavigationHistory {
    pub(crate) fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub(crate) fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    pub(crate) fn record_departure(&mut self, current: Option<&Selection>) {
        if let Some(current) = current {
            self.back.push(current.clone());
        }
        self.forward.clear();
    }

    pub(crate) fn back(&mut self, current: Option<&Selection>) -> Option<Selection> {
        let destination = self.back.pop()?;
        if let Some(current) = current {
            self.forward.push(current.clone());
        }
        Some(destination)
    }

    pub(crate) fn forward(&mut self, current: Option<&Selection>) -> Option<Selection> {
        let destination = self.forward.pop()?;
        if let Some(current) = current {
            self.back.push(current.clone());
        }
        Some(destination)
    }

    pub(crate) fn forget_conversation(&mut self, conversation_id: &str) {
        let is_removed = |selection: &Selection| selection.conversation_id() == conversation_id;
        self.back.retain(|frame| !is_removed(frame));
        self.forward.retain(|frame| !is_removed(frame));
    }
}

#[cfg(test)]
mod tests {
    use super::ChatNavigationHistory;
    use crate::app_state::Selection;

    #[test]
    fn back_and_forward_stop_at_the_first_selection() {
        let first = Selection::Chat("first".into());
        let second = Selection::Chat("second".into());
        let third = Selection::Chat("third".into());
        let mut history = ChatNavigationHistory::default();

        history.record_departure(None);
        history.record_departure(Some(&first));
        history.record_departure(Some(&second));

        assert_eq!(history.back(Some(&third)), Some(second.clone()));
        assert_eq!(history.back(Some(&second)), Some(first.clone()));
        assert_eq!(history.back(Some(&first)), None);
        assert_eq!(history.forward(Some(&first)), Some(second.clone()));
        assert_eq!(history.forward(Some(&second)), Some(third.clone()));
        assert_eq!(history.forward(Some(&third)), None);
    }

    #[test]
    fn a_new_departure_clears_forward_history() {
        let first = Selection::Chat("first".into());
        let second = Selection::Chat("second".into());
        let third = Selection::Chat("third".into());
        let mut history = ChatNavigationHistory::default();

        history.record_departure(None);
        history.record_departure(Some(&first));
        assert_eq!(history.back(Some(&second)), Some(first.clone()));

        history.record_departure(Some(&first));
        assert_eq!(history.forward(Some(&third)), None);
    }

    #[test]
    fn a_removed_conversation_is_discarded_from_both_stacks() {
        let first = Selection::Chat("first".into());
        let second = Selection::Chat("second".into());
        let mut back_history = ChatNavigationHistory::default();

        back_history.record_departure(None);
        back_history.record_departure(Some(&first));
        back_history.forget_conversation("first");
        assert_eq!(back_history.back(Some(&first)), None);

        let mut forward_history = ChatNavigationHistory::default();
        forward_history.record_departure(None);
        forward_history.record_departure(Some(&first));
        assert_eq!(forward_history.back(Some(&second)), Some(first.clone()));
        forward_history.forget_conversation("second");
        assert_eq!(forward_history.forward(Some(&first)), None);
    }
}
