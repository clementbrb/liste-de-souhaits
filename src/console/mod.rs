mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions::chat::send_unread_messages_recap;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(send_unread_messages_recap).daily_at("17:00");
}
