use crate::channel::Channel;

pub struct Route {
    pub recipient: String,
    pub channel: Box<dyn Channel>,
}

pub struct Dispatcher {
    routes: Vec<Route>,
    on_error: fn(&str, &str),
}

impl Dispatcher {
    pub fn new(on_error: fn(&str, &str)) -> Self {
        Dispatcher {
            routes: Vec::new(),
            on_error,
        }
    }

    pub fn add(&mut self, recipient: &str, channel: Box<dyn Channel>) {
        self.routes.push(Route {
            recipient: recipient.to_string(),
            channel,
        });
    }

    pub fn len(&self) -> usize {
        self.routes.len()
    }

    pub fn notify(&self, subject: &str, body: &str) -> usize {
        let mut sent = 0;
        for route in &self.routes {
            match deliver(route.channel.as_ref(), &route.recipient, subject, body) {
                Ok(()) => sent += 1,
                Err(reason) => (self.on_error)(route.channel.name(), &reason),
            }
        }
        sent
    }

    pub fn notify_where<P, F>(&self, subject: &str, body: &str, keep: P, mut on_sent: F)
    where
        P: Fn(&Route) -> bool,
        F: FnMut(&str),
    {
        self.routes
            .iter()
            .filter(|route| keep(*route))
            .filter(|route| deliver(route.channel.as_ref(), &route.recipient, subject, body).is_ok())
            .for_each(|route| on_sent(&route.recipient));
    }
}

pub fn deliver(channel: &dyn Channel, recipient: &str, subject: &str, body: &str) -> Result<(), String> {
    let text = channel.format(subject, body);
    channel.send(recipient, &text)
}

pub fn preview<C: Channel>(channel: &C, subject: &str, body: &str) -> String {
    format!("[{}] {}", channel.name(), channel.format(subject, body))
}
