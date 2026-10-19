use chrono::NaiveDate;
use log::info;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct User {
    name: String,
    birth_month: usize,
    birth_year: usize,
    max_age: f64,
    yearly_expenses: f64,
    frontload_factor: f64,
    input_file: String,
}

impl User {
    pub fn new(name: String, birth_month: usize, birth_year: usize) -> Self {
        User {
            name,
            birth_month,
            birth_year,
            max_age: 100.0,
            yearly_expenses: 0.0,
            frontload_factor: 1.0,
            input_file: String::from("Income_Assets.csv"),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn age_at_date(&self, now: NaiveDate) -> f64 {
        let birth =
            chrono::NaiveDate::from_ymd_opt(self.birth_year as i32, self.birth_month as u32, 1);
        let duration = now - birth.unwrap();
        let days = duration.num_days();

        days as f64 / 365.0
    }

    pub fn max_age(&self) -> f64 {
        self.max_age
    }

    pub fn yearly_expenses(&self) -> f64 {
        self.yearly_expenses
    }

    pub(crate) fn buffer(&self) -> f64 {
        self.frontload_factor
    }

    pub(crate) fn input_file(&self) -> &str {
        &self.input_file
    }

    pub(crate) fn length_of_retirement(&self, now: NaiveDate) -> f64 {
        self.max_age() - self.age_at_date(now)
    }

    // pub(crate) fn total_periods_of_retirement(&self) -> usize {
    //     self.length_of_retirement() as usize * self.periods_in_year()
    // }
}
