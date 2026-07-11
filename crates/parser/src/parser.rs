use crate::ast::*;

#[derive(Debug)]
pub enum ParseError {
    Io(std::io::Error),
    Yaml(serde_yaml::Error),
    Ladder(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Io(e) => write!(f, "IO error: {e}"),
            ParseError::Yaml(e) => write!(f, "YAML parse error: {e}"),
            ParseError::Ladder(e) => write!(f, "ladder parse error: {e}"),
        }
    }
}

impl std::error::Error for ParseError {}

impl From<std::io::Error> for ParseError {
    fn from(e: std::io::Error) -> Self {
        ParseError::Io(e)
    }
}

impl From<serde_yaml::Error> for ParseError {
    fn from(e: serde_yaml::Error) -> Self {
        ParseError::Yaml(e)
    }
}

pub fn parse_file(path: &str) -> Result<RungsFile, ParseError> {
    let content = std::fs::read_to_string(path)?;
    parse_str(&content)
}

pub fn parse_str(content: &str) -> Result<RungsFile, ParseError> {
    let rungs: RungsFile = serde_yaml::from_str(content)?;
    Ok(rungs)
}

pub fn parse_ladder(content: &str) -> Result<Vec<Network>, ParseError> {
    let mut parser = LadderParser {
        chars: content.chars().peekable(),
    };
    let mut networks = Vec::new();

    loop {
        parser.skip_whitespace();
        if parser.chars.peek().is_none() {
            break;
        }
        networks.push(parser.parse_network()?);
    }

    Ok(networks)
}

struct LadderParser<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl LadderParser<'_> {
    fn parse_network(&mut self) -> Result<Network, ParseError> {
        let mut elements = Vec::new();

        loop {
            self.skip_whitespace();
            match self.chars.peek() {
                None | Some(';') => {
                    if let Some(';') = self.chars.peek() {
                        self.chars.next();
                    }
                    break;
                }
                Some(_) => {
                    elements.push(self.parse_network_element()?);
                }
            }
        }

        Ok(Network { elements })
    }

    fn parse_parallel(&mut self) -> Result<Vec<Vec<NetworkElement>>, ParseError> {
        self.expect_char('[')?;
        let mut branches = Vec::new();

        loop {
            self.skip_whitespace();
            let mut branch = Vec::new();
            while let Some(&ch) = self.chars.peek() {
                if ch == ',' || ch == ']' {
                    break;
                }
                branch.push(self.parse_network_element()?);
            }
            branches.push(branch);

            self.skip_whitespace();
            match self.chars.peek() {
                Some(',') => {
                    self.chars.next();
                }
                Some(']') => {
                    self.chars.next();
                    break;
                }
                _ => {
                    return Err(ParseError::Ladder(
                        "expected ',' or ']' in parallel branch".into(),
                    ));
                }
            }
        }

        Ok(branches)
    }

    fn parse_network_element(&mut self) -> Result<NetworkElement, ParseError> {
        self.skip_whitespace();
        match self.chars.peek() {
            Some('[') => Ok(NetworkElement::Parallel(self.parse_parallel()?)),
            Some(_) => Ok(NetworkElement::Instr(self.parse_single_instruction()?)),
            None => Err(ParseError::Ladder("expected instruction or '['".into())),
        }
    }

    fn parse_single_instruction(&mut self) -> Result<Instruction, ParseError> {
        let name = self.parse_name()?;
        self.expect_char('(')?;
        let args = self.parse_args()?;
        self.expect_char(')')?;

        match name.as_str() {
            "XIC" => Ok(Instruction::Xic {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "XIO" => Ok(Instruction::Xio {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "OTE" => Ok(Instruction::Ote {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "OTL" => Ok(Instruction::Otl {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "OTU" => Ok(Instruction::Otu {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "ONS" => Ok(Instruction::Ons {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "TON" => Ok(Instruction::Ton {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "TOF" => Ok(Instruction::Tof {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "RTO" => Ok(Instruction::Rto {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "CTU" => Ok(Instruction::Ctu {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "CTD" => Ok(Instruction::Ctd {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "RES" => Ok(Instruction::Res {
                tag: args.into_iter().next().unwrap_or_default(),
            }),
            "EQ" => {
                if args.len() != 2 {
                    return Err(ParseError::Ladder("EQ expects 2 arguments".into()));
                }
                Ok(Instruction::Eq {
                    tag_a: args[0].clone(),
                    tag_b: args[1].clone(),
                })
            }
            "NE" => {
                if args.len() != 2 {
                    return Err(ParseError::Ladder("NE expects 2 arguments".into()));
                }
                Ok(Instruction::Ne {
                    tag_a: args[0].clone(),
                    tag_b: args[1].clone(),
                })
            }
            "GT" => {
                if args.len() != 2 {
                    return Err(ParseError::Ladder("GT expects 2 arguments".into()));
                }
                Ok(Instruction::Gt {
                    tag_a: args[0].clone(),
                    tag_b: args[1].clone(),
                })
            }
            "GE" => {
                if args.len() != 2 {
                    return Err(ParseError::Ladder("GE expects 2 arguments".into()));
                }
                Ok(Instruction::Ge {
                    tag_a: args[0].clone(),
                    tag_b: args[1].clone(),
                })
            }
            "LT" => {
                if args.len() != 2 {
                    return Err(ParseError::Ladder("LT expects 2 arguments".into()));
                }
                Ok(Instruction::Lt {
                    tag_a: args[0].clone(),
                    tag_b: args[1].clone(),
                })
            }
            "LE" => {
                if args.len() != 2 {
                    return Err(ParseError::Ladder("LE expects 2 arguments".into()));
                }
                Ok(Instruction::Le {
                    tag_a: args[0].clone(),
                    tag_b: args[1].clone(),
                })
            }
            "LIMIT" => {
                if args.len() != 3 {
                    return Err(ParseError::Ladder("LIMIT expects 3 arguments".into()));
                }
                Ok(Instruction::Limit {
                    low: args[0].clone(),
                    tag: args[1].clone(),
                    high: args[2].clone(),
                })
            }
            _ => Err(ParseError::Ladder(format!("unknown instruction: {name}"))),
        }
    }

    fn parse_name(&mut self) -> Result<String, ParseError> {
        let mut name = String::new();
        while let Some(&ch) = self.chars.peek() {
            if ch.is_ascii_uppercase() || ch == '_' {
                name.push(ch);
                self.chars.next();
            } else {
                break;
            }
        }
        if name.is_empty() {
            return Err(ParseError::Ladder("expected instruction name".into()));
        }
        Ok(name)
    }

    fn parse_args(&mut self) -> Result<Vec<String>, ParseError> {
        let mut args = Vec::new();
        loop {
            self.skip_whitespace();
            match self.chars.peek() {
                None | Some(')') => break,
                Some(',') => {
                    self.chars.next();
                }
                Some(_) => {
                    args.push(self.parse_arg()?);
                }
            }
        }
        Ok(args)
    }

    fn parse_arg(&mut self) -> Result<String, ParseError> {
        let mut arg = String::new();
        while let Some(&ch) = self.chars.peek() {
            if ch == ')' || ch == ',' || ch == ';' || ch == '[' || ch == ']' {
                break;
            }
            if !ch.is_whitespace() || !arg.is_empty() {
                arg.push(ch);
            }
            self.chars.next();
        }
        if arg.is_empty() {
            return Err(ParseError::Ladder("expected argument".into()));
        }
        Ok(arg)
    }

    fn expect_char(&mut self, expected: char) -> Result<(), ParseError> {
        self.skip_whitespace();
        match self.chars.next() {
            Some(ch) if ch == expected => Ok(()),
            Some(ch) => Err(ParseError::Ladder(format!(
                "expected '{expected}', got '{ch}'"
            ))),
            None => Err(ParseError::Ladder(format!(
                "expected '{expected}', got EOF"
            ))),
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(&ch) = self.chars.peek() {
            if ch.is_whitespace() {
                self.chars.next();
            } else {
                break;
            }
        }
    }
}
