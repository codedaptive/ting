use crate::channel::{Channel, Console, Email, Sms};
use crate::dispatch::{preview, Dispatcher, Route};

fn log_failure(channel: &str, reason: &str) {
    eprintln!("{channel} failed: {reason}");
}

pub fn build(admin_email: &str, oncall_phone: &str) -> Dispatcher {
    let mut dispatcher = Dispatcher::new(log_failure);
    dispatcher.add(
        admin_email,
        Box::new(Email {
            from: "alerts@example.com".to_string(),
        }),
    );
    dispatcher.add(oncall_phone, Box::new(Sms));
    dispatcher.add("local", Box::new(Console));
    dispatcher
}

pub fn raise(dispatcher: &Dispatcher, subject: &str, body: &str, urgent: bool) -> Vec<String> {
    let mut reached = Vec::new();
    let keep = |route: &Route| urgent || route.channel.name() != "sms";
    dispatcher.notify_where(subject, body, keep, |recipient| reached.push(recipient.to_string()));
    reached
}

pub fn broadcast(dispatcher: &Dispatcher, subject: &str, body: &str) -> String {
    let sent = dispatcher.notify(&subject.to_uppercase(), body);
    format!("broadcast reached {sent} of {} channels", dispatcher.len())
}

pub fn dry_run(subject: &str, body: &str) -> Vec<String> {
    vec![preview(&Sms, subject, body), preview(&Console, subject, body)]
}
