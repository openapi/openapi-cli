//! The country layer shared by every country-scoped command.
//!
//! Openapi® endpoints follow one naming convention: a country or region
//! prefix, then the operation (`/IT-start`, `/DE-start`, `/UK-car`,
//! `/EU-start`, `/WW-messages`). This module turns the user's `--country`
//! into that prefix, so a command never hard-codes `IT-` and adding a
//! country becomes a one-line change in the command's list of supported
//! countries.

use std::fmt;
use std::str::FromStr;

use anyhow::{Result, bail};
use clap::Args;

/// Where users can follow (and help with) countries that are not wired yet.
const TRACKING_ISSUE: &str = "https://github.com/openapi/openapi-cli/issues/15";

/// A country (ISO 3166-1 alpha-2) or one of the two Openapi® regions:
/// `EU` (European Union) and `WW` (worldwide).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Country([u8; 2]);

impl Country {
    pub const IT: Country = Country(*b"IT");
    pub const DE: Country = Country(*b"DE");

    /// The canonical code: always upper case, and `GB` for the United Kingdom.
    pub fn code(&self) -> &str {
        // Only ASCII upper-case letters are ever stored.
        std::str::from_utf8(&self.0).expect("country codes are ASCII")
    }

    /// The endpoint prefix `service` uses for this country.
    ///
    /// Services agree on ISO codes, with one exception: the automotive
    /// service spells the United Kingdom `UK` (`/UK-car`), while the others
    /// use `GB` (`/GB-start`).
    pub fn prefix(&self, service: &str) -> &str {
        match (service, self.code()) {
            ("automotive", "GB") => "UK",
            (_, code) => code,
        }
    }
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Country {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let code = input.trim().to_ascii_uppercase();
        let code = match code.as_str() {
            "UK" => "GB",
            other => other,
        };
        if code == "EU" || code == "WW" || ISO_3166_ALPHA2.binary_search(&code).is_ok() {
            let bytes = code.as_bytes();
            Ok(Country([bytes[0], bytes[1]]))
        } else {
            Err(format!(
                "`{}` is not a country code: use an ISO 3166-1 alpha-2 code \
                 such as IT, DE, FR or GB, or EU / WW",
                input.trim()
            ))
        }
    }
}

/// The `--country` option. Flatten it into a service command to make all of
/// its subcommands country-aware:
///
/// ```ignore
/// Company {
///     #[command(flatten)]
///     country: CountryArg,
///     #[command(subcommand)]
///     command: company::CompanyCommands,
/// }
/// ```
#[derive(Debug, Clone, Args)]
pub struct CountryArg {
    /// Country to query: ISO 3166-1 alpha-2 code (IT, DE, FR, GB or UK…), or EU / WW
    #[arg(long, global = true, default_value = "IT", value_name = "CODE")]
    pub country: Country,
}

/// Builds the endpoint path (without leading slash) of `operation` for
/// `country`, e.g. `DE-start`.
///
/// `command` is the user-facing name, such as `company pec`, and `supported`
/// lists the countries the command is wired for. Any other country fails here,
/// before a request is sent, with a message that lists the supported ones.
pub fn endpoint(
    service: &str,
    command: &str,
    supported: &[Country],
    country: Country,
    operation: &str,
) -> Result<String> {
    if !supported.contains(&country) {
        let list = supported
            .iter()
            .map(Country::code)
            .collect::<Vec<_>>()
            .join(", ");
        bail!(
            "`{command}` is not available for {country} (supported: {list})\n\
             More countries are on the way: {TRACKING_ISSUE}"
        );
    }
    Ok(format!("{}-{}", country.prefix(service), operation))
}

/// ISO 3166-1 alpha-2 officially assigned codes, sorted for binary search.
const ISO_3166_ALPHA2: &[&str] = &[
    "AD", "AE", "AF", "AG", "AI", "AL", "AM", "AO", "AQ", "AR", "AS", "AT", "AU", "AW", "AX", "AZ",
    "BA", "BB", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BL", "BM", "BN", "BO", "BQ", "BR", "BS",
    "BT", "BV", "BW", "BY", "BZ", "CA", "CC", "CD", "CF", "CG", "CH", "CI", "CK", "CL", "CM", "CN",
    "CO", "CR", "CU", "CV", "CW", "CX", "CY", "CZ", "DE", "DJ", "DK", "DM", "DO", "DZ", "EC", "EE",
    "EG", "EH", "ER", "ES", "ET", "FI", "FJ", "FK", "FM", "FO", "FR", "GA", "GB", "GD", "GE", "GF",
    "GG", "GH", "GI", "GL", "GM", "GN", "GP", "GQ", "GR", "GS", "GT", "GU", "GW", "GY", "HK", "HM",
    "HN", "HR", "HT", "HU", "ID", "IE", "IL", "IM", "IN", "IO", "IQ", "IR", "IS", "IT", "JE", "JM",
    "JO", "JP", "KE", "KG", "KH", "KI", "KM", "KN", "KP", "KR", "KW", "KY", "KZ", "LA", "LB", "LC",
    "LI", "LK", "LR", "LS", "LT", "LU", "LV", "LY", "MA", "MC", "MD", "ME", "MF", "MG", "MH", "MK",
    "ML", "MM", "MN", "MO", "MP", "MQ", "MR", "MS", "MT", "MU", "MV", "MW", "MX", "MY", "MZ", "NA",
    "NC", "NE", "NF", "NG", "NI", "NL", "NO", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG",
    "PH", "PK", "PL", "PM", "PN", "PR", "PS", "PT", "PW", "PY", "QA", "RE", "RO", "RS", "RU", "RW",
    "SA", "SB", "SC", "SD", "SE", "SG", "SH", "SI", "SJ", "SK", "SL", "SM", "SN", "SO", "SR", "SS",
    "ST", "SV", "SX", "SY", "SZ", "TC", "TD", "TF", "TG", "TH", "TJ", "TK", "TL", "TM", "TN", "TO",
    "TR", "TT", "TV", "TW", "TZ", "UA", "UG", "UM", "US", "UY", "UZ", "VA", "VC", "VE", "VG", "VI",
    "VN", "VU", "WF", "WS", "YE", "YT", "ZA", "ZM", "ZW",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn c(code: &str) -> Country {
        code.parse().unwrap()
    }

    #[test]
    fn iso_list_is_sorted_and_complete() {
        assert_eq!(ISO_3166_ALPHA2.len(), 249);
        assert!(ISO_3166_ALPHA2.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn parses_case_insensitively() {
        assert_eq!(c("de"), Country::DE);
        assert_eq!(c("De"), Country::DE);
        assert_eq!(c(" it "), Country::IT);
    }

    #[test]
    fn uk_is_an_alias_for_gb() {
        assert_eq!(c("UK"), c("GB"));
        assert_eq!(c("uk").code(), "GB");
    }

    #[test]
    fn accepts_openapi_regions() {
        assert_eq!(c("eu").code(), "EU");
        assert_eq!(c("ww").code(), "WW");
    }

    #[test]
    fn rejects_invalid_codes() {
        for bad in ["", "I", "ITA", "XX", "12", "D3", "Italy", "ÄÖ"] {
            let err = bad.parse::<Country>().unwrap_err();
            assert!(err.contains("not a country code"), "{bad}: {err}");
        }
    }

    #[test]
    fn prefix_handles_the_automotive_uk_quirk() {
        let gb = c("GB");
        assert_eq!(gb.prefix("company"), "GB");
        assert_eq!(gb.prefix("automotive"), "UK");
        assert_eq!(c("uk").prefix("automotive"), "UK");
        assert_eq!(Country::DE.prefix("automotive"), "DE");
    }

    #[test]
    fn endpoint_builds_the_prefixed_path() {
        let supported = [Country::IT, Country::DE];
        let path = endpoint("company", "company start", &supported, Country::DE, "start");
        assert_eq!(path.unwrap(), "DE-start");
        let path = endpoint("automotive", "automotive car", &[c("GB")], c("UK"), "car");
        assert_eq!(path.unwrap(), "UK-car");
    }

    #[test]
    fn endpoint_rejects_unsupported_countries() {
        let err = endpoint("company", "company pec", &[Country::IT], Country::DE, "pec")
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("`company pec` is not available for DE (supported: IT)"));
        assert!(err.contains(TRACKING_ISSUE));
    }
}
