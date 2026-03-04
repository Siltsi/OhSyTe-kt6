mod birthday;
mod events;
mod providers;

use crate::events::{Category, Event, MonthDay};
use crate::providers::{EventProvider, SimpleProvider};
use chrono::{Datelike, Local, NaiveDate};
use std::error::Error;

pub fn run() -> Result<(), Box<dyn Error>> {
    birthday::handle_birthday();

    let mut events: Vec<Event> = Vec::new();

    // Create an instance of our simple event provider
    // and use it to get any events it has to provide:
    let test_provider = SimpleProvider::new("test");
    test_provider.get_events(&mut events);

    let today: NaiveDate = Local::now().date_naive();
    let today_month_day = MonthDay::new(today.month(), today.day());

    for event in events {
        if today_month_day == event.month_day() {
            println!("{}", event);
        }
    }
    Ok(())
}
