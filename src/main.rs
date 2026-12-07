mod asset;
mod config;
mod income;
mod incomeasset;
mod market;
mod period;
mod user;
mod utils;

use asset::AssetWithValue;
use chrono::NaiveDate;
use config::Configuration;
use env_logger::Env;
use income::IncomeWithValue;
use incomeasset::IncomeAsset;
use simplecsv::csv::{CSVBuilder, CSVFile};

use log::{debug, error, info};
use std::io::Write;

use crate::{market::MarketConditions, period::Period, user::User};

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info"))
        .format_timestamp(None)
        .format(|buf, record| writeln!(buf, "{}", record.args()))
        .init();

    if let Err(e) = application() {
        error!("Application failed: {}", e);
        std::process::exit(1);
    }
}

/// Main application logic
fn application() -> Result<(), Box<dyn std::error::Error>> {
    info!("Starting SWONO!");

    let configurations = load_configurations()?;
    let configuration = &configurations[0];

    let input_data = load_input_data(configuration)?;
    let complete_asset_list = load_income_assets(&input_data, configuration);
    let current_user = configuration.user();
    let market = configuration.market();
    let output_builder =
        CSVBuilder::new().header("age,total_asset,unlocked_asset,spending".to_lowercase());

    // Process simulation logic with loaded configuration
    let rows = process_simulation_results(complete_asset_list, current_user, market)?;

    let _ = output_builder.rows(rows).build().save_to_file("output.csv");

    info!("\n{current_user:?}");
    Ok(())
}

/// Loads input data from CSV file
fn load_input_data(configuration: &Configuration) -> Result<CSVFile, Box<dyn std::error::Error>> {
    info!(
        "Loading Input values from {}",
        configuration.user().input_file()
    );
    let result =
        simplecsv::parse_from_file(configuration.user().input_file(), true).map_err(|error| {
            error!(
                "Error parsing input file : {} Error: {}",
                configuration.user().input_file(),
                error
            );
            format!("Failed to parse input file: {}", error)
        })?;
    Ok(result)
}

/// Loads all income and asset data from CSV
fn load_income_assets<'a>(
    input_data: &'a CSVFile,
    configuration: &'a Configuration,
) -> Vec<IncomeAsset<'a>> {
    let size = input_data.data().len();
    debug!("Size of the input data file : {size}");

    (0..size)
        .map(|i| load_single_income_assets(input_data, configuration, i))
        .collect()
}

/// Loads income and asset data for a single row
fn load_single_income_assets<'a>(
    input_data: &'a CSVFile,
    configuration: &'a Configuration,
    index: usize,
) -> IncomeAsset<'a> {
    let input_date_str = input_data.get_value_by_index(index, 0).unwrap_or_default();
    let input_date = NaiveDate::parse_from_str(&input_date_str, "%Y-%m-%d").unwrap_or_default();

    // Load assets
    let asset_list: Vec<AssetWithValue> = configuration
        .assets()
        .iter()
        .map(|asset| {
            let value = input_data
                .get_value_by_name(index, asset.name())
                .unwrap_or_default()
                .parse::<f64>()
                .unwrap_or(0.0);
            debug!(
                "Parsed Asset {} with {:.2} at {}",
                asset.name(),
                value,
                asset.start_age()
            );
            AssetWithValue::new(asset, value)
        })
        .collect();

    // Load income
    let income_list: Vec<IncomeWithValue> = configuration
        .income()
        .iter()
        .map(|income| {
            let value = input_data
                .get_value_by_name(index, income.name())
                .unwrap_or_default()
                .parse::<f64>()
                .unwrap_or(0.0);
            debug!(
                "Parsed Income {} with {:.2} at {}",
                income.name(),
                value,
                income.start_age()
            );
            IncomeWithValue::new(income, value)
        })
        .collect();

    IncomeAsset::new(input_date, income_list, asset_list)
}

/// Loads configuration file
fn load_configuration(config_file_name: &str) -> Result<Configuration, Box<dyn std::error::Error>> {
    debug!("Loading configuration file : {config_file_name}");
    let result = Configuration::new_from_file(config_file_name).map_err(|error| {
        error!("Cannot load config file: {config_file_name}. Error: {error}");
        format!("Failed to load config file: {}", error)
    })?;
    Ok(result)
}

/// Loads all configurations
fn load_configurations() -> Result<Vec<Configuration>, Box<dyn std::error::Error>> {
    let config_names = ["swono.config.toml"];
    let mut configs = Vec::new();

    for cn in config_names {
        configs.push(load_configuration(cn)?);
    }

    Ok(configs)
}

/// Process simulation results and generate output
fn process_simulation_results(
    complete_asset_list: Vec<IncomeAsset>,
    current_user: &User,
    market: &MarketConditions,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut rows: Vec<String> = Vec::new();
    for current_incomeasset in complete_asset_list {
        info!("\n-----------------------------------");
        let total_starting_asset: f64 = current_incomeasset.total_asset_value();
        info!(
            "{:?} Total Asset : ${total_starting_asset:.2}",
            current_incomeasset.input_date()
        );

        // Process the current line
        let result = simulate(current_incomeasset, current_user, market);
        rows.push(result);
    }
    Ok(rows)
}

fn simulate(income_asset: IncomeAsset, user: &User, market: &MarketConditions) -> String {
    // Total periods left
    let total_periods =
        user.length_of_retirement(income_asset.input_date()) * market.periods_in_year() as f64;

    // Current period
    let current_age =
        utils::calculate_age(user, income_asset.input_date(), 0, market.periods_in_year());
    let mut current_period = Period::new(0, current_age, income_asset.clone(), market);

    // Current unlocked assets
    let assets_now = current_period
        .income_asset()
        .total_unlocked_assets_value(current_age);
    let assets_future = current_period
        .income_asset()
        .total_locked_assets_value(current_age);

    // Next unlock period
    let next_unlock_age = current_period
        .income_asset()
        .assets_locked(current_age)
        .iter()
        .map(|a| a.config().start_age())
        .min_by(|a, b| a.partial_cmp(b).expect("Reason"))
        .unwrap_or_default();

    // Periods until the next assets unlocks
    let next_unlock_period = (next_unlock_age - current_age) * market.periods_in_year() as f64;
    info!("Age {current_age:.2} : NextUnlockAge {next_unlock_age:.2} : {next_unlock_period:.2} TotalPeriodsLeft: {total_periods:.2}");

    let front_loading_factor = f64::min(0.99999, user.buffer());
    let withdrawal_unlocked = assets_now * (1.0 - front_loading_factor)
        / (1.0 - front_loading_factor.powf(next_unlock_period));

    let withdrawal_total = (assets_now + assets_future) * (1.0 - front_loading_factor)
        / (1.0 - front_loading_factor.powf(total_periods));

    let current_income = current_period
        .income_asset()
        .total_unlocked_income_value(current_age)
        / market.periods_in_year() as f64;

    let factor = current_period
        .income_asset()
        .total_unlocked_assets_value(current_age)
        / current_period.income_asset().total_asset_value();

    let spending_allassets = withdrawal_total + current_income;
    let spending_unlocked = withdrawal_unlocked + current_income;
    current_period.set_spending(f64::min(spending_unlocked, spending_allassets));

    info!("{}", current_period);
    info!("UnlockedAssetsFactor: {factor:.2} Spending (All Assets): ${spending_allassets:.2} Spending (Unlocked Assets): ${spending_unlocked:.2}");
    format!(
        "{current_age:.2},{assets_now},{},{spending_allassets:.2}",
        income_asset.total_asset_value()
    )
}
