use anyhow::Result;
use clap::Subcommand;

use crate::client::ApiClient;
use crate::country::{self, Country};

const PROD: &str = "https://company.openapi.com";
const SANDBOX: &str = "https://test.company.openapi.com";
const SERVICE: &str = "company";

#[derive(Debug, Subcommand)]
pub enum CompanyCommands {
    /// Search for Italian companies
    Search {
        /// Company name or tax code
        #[arg(long)]
        query: String,
    },
    /// Get basic company data (countries: IT, DE)
    Start {
        /// VAT number, tax code, company number, or Openapi company ID
        #[arg(long)]
        code: String,
    },
    /// Get advanced company data (IT-advanced)
    Advanced {
        /// VAT code, tax code, or ID
        #[arg(long)]
        code: String,
    },
    /// Get company PEC
    Pec {
        /// VAT code, tax code, or ID
        #[arg(long)]
        code: String,
    },
    /// Get company shareholders (IT-shareholders)
    Shareholders {
        /// VAT code, tax code, or ID
        #[arg(long)]
        code: String,
    },
    /// Get company address
    Address {
        /// VAT code, tax code, or ID
        #[arg(long)]
        code: String,
    },
    /// Get SDI code
    Sdicode {
        /// VAT code, tax code, or ID
        #[arg(long)]
        code: String,
    },
    /// List legal forms
    Legalforms,
}

impl CompanyCommands {
    /// The subcommand name, as the user types it.
    fn name(&self) -> &'static str {
        match self {
            Self::Search { .. } => "search",
            Self::Start { .. } => "start",
            Self::Advanced { .. } => "advanced",
            Self::Pec { .. } => "pec",
            Self::Shareholders { .. } => "shareholders",
            Self::Address { .. } => "address",
            Self::Sdicode { .. } => "sdicode",
            Self::Legalforms => "legalforms",
        }
    }

    /// The countries this subcommand is wired for. To add one, add it here.
    fn countries(&self) -> &'static [Country] {
        match self {
            Self::Start { .. } => &[Country::IT, Country::DE],
            _ => &[Country::IT],
        }
    }

    /// The request path, relative to the service base URL.
    fn path(&self, country: Country) -> Result<String> {
        let command = format!("{SERVICE} {}", self.name());
        let op = |operation: &str| {
            country::endpoint(SERVICE, &command, self.countries(), country, operation)
        };
        Ok(match self {
            Self::Search { query } => format!("{}?name={}", op("search")?, query),
            Self::Start { code } => format!("{}/{}", op("start")?, code),
            Self::Advanced { code } => format!("{}/{}", op("advanced")?, code),
            Self::Pec { code } => format!("{}/{}", op("pec")?, code),
            Self::Shareholders { code } => format!("{}/{}", op("shareholders")?, code),
            Self::Address { code } => format!("{}/{}", op("address")?, code),
            Self::Sdicode { code } => format!("{}/{}", op("sdicode")?, code),
            Self::Legalforms => op("legalforms")?,
        })
    }
}

pub async fn execute(cmd: &CompanyCommands, country: Country, client: &ApiClient) -> Result<()> {
    // Resolve the path first: an unsupported country fails before any request.
    let path = cmd.path(country)?;
    let base = client.base_url(PROD, SANDBOX);
    let resp = client.get(&format!("{base}/{path}")).await?;
    println!("{}", serde_json::to_string_pretty(&resp)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(s: &str) -> String {
        s.to_string()
    }

    #[test]
    fn italian_paths_are_unchanged() {
        let it = Country::IT;
        let cases = [
            (
                CompanyCommands::Search {
                    query: code("Openapi"),
                },
                "IT-search?name=Openapi",
            ),
            (CompanyCommands::Start { code: code("123") }, "IT-start/123"),
            (
                CompanyCommands::Advanced { code: code("123") },
                "IT-advanced/123",
            ),
            (CompanyCommands::Pec { code: code("123") }, "IT-pec/123"),
            (
                CompanyCommands::Shareholders { code: code("123") },
                "IT-shareholders/123",
            ),
            (
                CompanyCommands::Address { code: code("123") },
                "IT-address/123",
            ),
            (
                CompanyCommands::Sdicode { code: code("123") },
                "IT-sdicode/123",
            ),
            (CompanyCommands::Legalforms, "IT-legalforms"),
        ];
        for (cmd, expected) in cases {
            assert_eq!(cmd.path(it).unwrap(), expected);
        }
    }

    #[test]
    fn start_supports_germany() {
        let cmd = CompanyCommands::Start {
            code: code("DE123456789"),
        };
        assert_eq!(cmd.path(Country::DE).unwrap(), "DE-start/DE123456789");
    }

    #[test]
    fn other_subcommands_reject_germany() {
        let cmd = CompanyCommands::Pec { code: code("123") };
        let err = cmd.path(Country::DE).unwrap_err().to_string();
        assert!(err.starts_with("`company pec` is not available for DE (supported: IT)"));
    }
}
