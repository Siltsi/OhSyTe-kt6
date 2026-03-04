use crate::EventProvider;
use crate::events::{Event, Category, MonthDay};
use chrono::{NaiveDate};

pub struct MyProvider {
    name: String,
}

impl MyProvider {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl EventProvider for MyProvider {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn get_events(&self, events: &mut Vec<Event>) {
        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2001, 1, 15).unwrap(),
            String::from("Wikipedia, a free Wiki or content encyclopedia, is launched by Jimmy Wales and Larry Sanger"),
            Category::from_str("internet/wikipedia"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2005, 1, 15).unwrap(),
            String::from("ESA's SMART-1 lunar orbiter discovers elements such as calcium, aluminum, silicon, iron, and other surface elements on the moon"),
            Category::from_str("space/esa"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2016, 1, 16).unwrap(),
            String::from("First-ever flower grown in space: a zinnia aboard the International Space Station using NASA's Veggie system"),
            Category::from_str("space/nasa"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2013, 1, 17).unwrap(),
            String::from("Japan unveils plans to build the world's largest wind farm near the Fukushima Daiichi Nuclear Power Plant"),
            Category::from_str("electricity/japan"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2022, 1, 18).unwrap(),
            String::from("Microsoft announces it is buying Activision Blizzard, publisher of online games Call of Duty, World of Warcraft, and Candy Crush, for $70 billion, the biggest-ever gaming and tech takeover"),
            Category::from_str("games/microsoft"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2013, 1, 19).unwrap(),
            String::from("Calcium deposits are discovered on Mars by NASA's Curiosity rover"),
            Category::from_str("space/nasa"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2022, 1, 19).unwrap(),
            String::from("5G cellphone service launches in the US with airlines claiming it could interfere with airplane technologies"),
            Category::from_str("tech/5g"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2025, 1, 20).unwrap(),
            String::from("Chinese startup DeepSeek launches the AI model R1, with capabilities similar to other AI models but at a fraction of the cost, prompting experts to call it a Sputnik moment"),
            Category::from_str("ai/china"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2004, 1, 21).unwrap(),
            String::from("NASA's MER-A (the Mars Rover Spirit) ceases communication with mission control. The problem lies with Flash Memory management and is fixed remotely from Earth on February 6"),
            Category::from_str("space/nasa"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(1968, 1, 23).unwrap(),
            String::from("NASA's Apollo 5: First unmanned test flight of Apollo Lunar Module is launched in earth orbit by Saturn 1B"),
            Category::from_str("space/nasa"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(1979, 1, 25).unwrap(),
            String::from("First documented case of a robot killing a human in the US"),
            Category::from_str("robots/ai"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(2025, 1, 27).unwrap(),
            String::from("Stocks of Nvidia, leading supplier of AI chips, lose $588.8 billion in market value — the most a stock has ever lost in a single day, after the release of a Chinese AI model by DeepSeek"),
            Category::from_str("ai/nvidia"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(1979, 1, 24).unwrap(),
            String::from("US performs nuclear test at Nevada Test Site"),
            Category::from_str("nuclear/us"),
        ));

        events.push(Event::new_singular(
            NaiveDate::from_ymd_opt(1964, 1, 25).unwrap(),
            String::from("Echo 2, US communications satellite launched"),
            Category::from_str("space/us"),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn event_count() {
        let mut events: Vec<Event> = Vec::new();
        let test_provider = MyProvider::new("test");
        test_provider.get_events(&mut events);

        assert_eq!(events.len(), 14);
    }

    #[test]
    fn first_event() {
        let mut events: Vec<Event> = Vec::new();
        let test_provider = MyProvider::new("test");
        test_provider.get_events(&mut events);

        assert_eq!(
            events[0],
            Event::new_singular(
                NaiveDate::from_ymd_opt(2001, 1, 15).unwrap(),
                "Wikipedia, a free Wiki or content encyclopedia, is launched by Jimmy Wales and Larry Sanger".to_string(),
                Category::new("internet", "wikipedia"),
            )
        );
    }

    #[test]
    fn last_event() {
        let mut events: Vec<Event> = Vec::new();
        let test_provider = MyProvider::new("test");
        test_provider.get_events(&mut events);

        assert_eq!(
            events[13],
            Event::new_singular(
                NaiveDate::from_ymd_opt(1964, 1, 25).unwrap(),
                "Echo 2, US communications satellite launched".to_string(),
                Category::new("space", "us"),
            )
        );
    }

    #[test]
    fn provider_name() {
        let test_provider = MyProvider::new("test");
        assert_eq!(test_provider.name(), "test".to_string());
    }

    #[test]
    fn search_for_date() {
        let mut events: Vec<Event> = Vec::new();
        let test_provider = MyProvider::new("test");
        test_provider.get_events(&mut events);

        let mut matches: Vec<Event> = Vec::new();

        for event in &events {
            if event.month_day() == MonthDay::new(1, 19) {
                matches.push(event.clone());
            }
        }
        
        assert_eq!(matches.len(), 2);
    }
}
