use std::sync::Arc;

use wayle_config::schemas::modules::notification::IconSource;
use wayle_notification::core::notification::Notification;

use super::{super::notification_item::messages::NotificationItemInit, NotificationGroup};
use crate::shell::notification_popup::helpers::{ResolvedIcon, resolve_icon};

const MAX_VISIBLE_ITEMS: usize = 3;

/// Returns true when two lists reference the same values in the same order.
///
/// A replaced notification reuses its ID but arrives as a new notification
/// object, so comparisons must use identity rather than ID equality.
fn arcs_match<T>(left: &[Arc<T>], right: &[Arc<T>]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right.iter())
            .all(|(l, r)| Arc::ptr_eq(l, r))
}

impl NotificationGroup {
    pub(super) fn reconcile_items(&mut self, notifications: Vec<Arc<Notification>>) {
        self.update_metadata(&notifications);

        let cap = self.visible_cap(notifications.len());
        let visible = &notifications[..notifications.len().min(cap)];
        self.overflow_count = notifications.len().saturating_sub(cap);

        self.rebuild_items_if_changed(visible);
        self.notifications = notifications;
    }

    pub(super) fn reset_to_default_cap(&mut self) {
        if self.items.len() <= MAX_VISIBLE_ITEMS {
            return;
        }

        {
            let mut guard = self.items.guard();
            while guard.len() > MAX_VISIBLE_ITEMS {
                guard.pop_back();
            }
        }

        self.overflow_count = self.notifications.len().saturating_sub(MAX_VISIBLE_ITEMS);
    }

    pub(super) fn show_all_items(&mut self) {
        let remaining = &self.notifications[self.items.len()..];
        if remaining.is_empty() {
            self.overflow_count = 0;
            return;
        }

        let inits: Vec<_> = remaining
            .iter()
            .map(|notification| build_item_init(self.icon_source, notification))
            .collect();

        {
            let mut guard = self.items.guard();
            for init in inits {
                guard.push_back(init);
            }
        }

        self.overflow_count = 0;
    }

    pub(super) fn resolve_group_icon(
        _icon_source: IconSource,
        notifications: &[Arc<Notification>],
    ) -> Option<String> {
        let first = notifications.first()?;
        let resolved = resolve_icon(
            IconSource::Mapped,
            &first.app_name.get(),
            &first.app_icon.get(),
            &first.image_path.get(),
            &first.desktop_entry.get(),
        );

        match resolved {
            ResolvedIcon::Named(name) => Some(name),
            _ => None,
        }
    }

    fn update_metadata(&mut self, notifications: &[Arc<Notification>]) {
        self.total_count = notifications.len();
        self.count = notifications.len();

        self.preview = notifications
            .first()
            .map(|notification| notification.summary.get())
            .unwrap_or_default();
    }

    fn visible_cap(&self, total: usize) -> usize {
        let showing_all = self.items.len() > MAX_VISIBLE_ITEMS;
        if showing_all {
            total
        } else {
            MAX_VISIBLE_ITEMS
        }
    }

    fn rebuild_items_if_changed(&mut self, visible: &[Arc<Notification>]) {
        let old_notifications: Vec<Arc<Notification>> = (0..self.items.len())
            .filter_map(|idx| self.items.get(idx).map(|item| item.notification.clone()))
            .collect();

        if arcs_match(&old_notifications, visible) {
            return;
        }

        let inits: Vec<_> = visible
            .iter()
            .map(|notification| build_item_init(self.icon_source, notification))
            .collect();

        {
            let mut guard = self.items.guard();
            guard.clear();

            for init in inits {
                guard.push_back(init);
            }
        }
    }
}

fn build_item_init(
    icon_source: IconSource,
    notification: &Arc<Notification>,
) -> NotificationItemInit {
    let resolved_icon = resolve_icon(
        icon_source,
        &notification.app_name.get(),
        &notification.app_icon.get(),
        &notification.image_path.get(),
        &notification.desktop_entry.get(),
    );

    NotificationItemInit {
        notification: notification.clone(),
        resolved_icon,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arcs_match_true_for_identical_lists() {
        let item = Arc::new("same".to_owned());
        let left = vec![item.clone(), Arc::new("other".to_owned())];
        let right = vec![item.clone(), left[1].clone()];

        assert!(arcs_match(&left, &right));
    }

    #[test]
    fn arcs_match_false_for_replaced_item() {
        // A replaced notification reuses its ID but arrives as a fresh object.
        let left = vec![Arc::new("old".to_owned())];
        let right = vec![Arc::new("new".to_owned())];

        assert!(!arcs_match(&left, &right));
    }

    #[test]
    fn arcs_match_false_for_different_lengths() {
        let item = Arc::new("item".to_owned());
        let left = vec![item.clone(), item.clone()];
        let right = vec![item];

        assert!(!arcs_match(&left, &right));
    }

    #[test]
    fn arcs_match_false_for_reordered_items() {
        let first = Arc::new("first".to_owned());
        let second = Arc::new("second".to_owned());
        let left = vec![first.clone(), second.clone()];
        let right = vec![second.clone(), first.clone()];

        assert!(!arcs_match(&left, &right));
    }
}
