//! Evaluate the supported static subset of Traktor v1 Smartlist expressions.
use super::super::SmartDefinition;
use super::{identity_hash, SourcePlaylist, SourceTrack, Track};

enum Field {
    Artist,
    Genre,
    Title,
}
enum Operator {
    Contains,
    Equals,
    NotEquals,
}
enum Rule {
    Match(Field, Operator, String),
    And(Box<Rule>, Box<Rule>),
    Or(Box<Rule>, Box<Rule>),
}

struct Parser {
    chars: Vec<char>,
    index: usize,
    depth: usize,
    terms: usize,
}

pub(super) struct MaterializeContext<'a> {
    pub tracks: &'a std::collections::HashMap<String, Track>,
    pub order: &'a [String],
    pub complete_collection: bool,
    pub remaining: &'a mut usize,
}

impl Parser {
    fn peek(&mut self) -> Option<char> {
        while self
            .chars
            .get(self.index)
            .is_some_and(|ch| ch.is_whitespace())
        {
            self.index += 1;
        }
        self.chars.get(self.index).copied()
    }
    fn consume(&mut self, ch: char) -> bool {
        if self.peek() == Some(ch) {
            self.index += 1;
            true
        } else {
            false
        }
    }
    fn or(&mut self) -> Option<Rule> {
        let mut rule = self.and()?;
        while self.consume('|') {
            rule = Rule::Or(Box::new(rule), Box::new(self.and()?));
        }
        Some(rule)
    }
    fn and(&mut self) -> Option<Rule> {
        let mut rule = self.atom()?;
        while self.consume('&') {
            rule = Rule::And(Box::new(rule), Box::new(self.atom()?));
        }
        Some(rule)
    }
    fn atom(&mut self) -> Option<Rule> {
        self.terms += 1;
        if self.terms > 128 || self.depth > 16 {
            return None;
        }
        if self.consume('(') {
            self.depth += 1;
            let rule = self.or()?;
            self.depth -= 1;
            return self.consume(')').then_some(rule);
        }
        if !self.consume('$') {
            return None;
        }
        let start = self.index;
        while self
            .chars
            .get(self.index)
            .is_some_and(|ch| ch.is_ascii_alphabetic())
        {
            self.index += 1;
        }
        let name: String = self.chars[start..self.index].iter().collect();
        let field = match name.to_ascii_uppercase().as_str() {
            "ARTIST" => Field::Artist,
            "GENRE" => Field::Genre,
            "TITLE" => Field::Title,
            _ => return None,
        };
        let operator = if self.consume('%') {
            Operator::Contains
        } else if self.consume('=') {
            Operator::Equals
        } else if self.consume('<') && self.consume('>') {
            Operator::NotEquals
        } else {
            return None;
        };
        if !self.consume('"') {
            return None;
        }
        let start = self.index;
        while self.chars.get(self.index).is_some_and(|ch| *ch != '"') {
            self.index += 1;
        }
        let value: String = self.chars.get(start..self.index)?.iter().collect();
        if !self.consume('"') || value.is_empty() {
            return None;
        }
        Some(Rule::Match(field, operator, value.to_lowercase()))
    }
}

impl Rule {
    fn evaluate(&self, track: &Track) -> Option<bool> {
        match self {
            Rule::Match(field, op, value) => {
                let text = match field {
                    Field::Artist => track.artist.as_ref(),
                    Field::Genre => track.genre.as_ref(),
                    Field::Title => track.title.as_ref(),
                }?
                .to_lowercase();
                Some(match op {
                    Operator::Contains => text.contains(value),
                    Operator::Equals => text == *value,
                    Operator::NotEquals => text != *value,
                })
            }
            Rule::And(left, right) => Some(left.evaluate(track)? && right.evaluate(track)?),
            Rule::Or(left, right) => Some(left.evaluate(track)? || right.evaluate(track)?),
        }
    }
}

pub(super) fn materialize(
    key: String,
    name: String,
    query: Option<String>,
    version: Option<String>,
    context: MaterializeContext<'_>,
) -> SourcePlaylist {
    let MaterializeContext {
        tracks,
        order,
        complete_collection,
        remaining,
    } = context;
    let mut definition = SmartDefinition {
        query,
        version,
        state: "unsupported_rule".into(),
        detail: "The expression is outside the supported Traktor v1 subset.".into(),
    };
    let rule = if definition.version.as_deref().map(str::trim) == Some("1") {
        definition
            .query
            .as_deref()
            .filter(|query| query.len() <= 4096)
            .and_then(|query| {
                let mut parser = Parser {
                    chars: query.chars().collect(),
                    index: 0,
                    depth: 0,
                    terms: 0,
                };
                let rule = parser.or()?;
                parser.peek().is_none().then_some(rule)
            })
    } else {
        None
    };
    let mut items = Vec::new();
    if let Some(rule) = rule {
        if !complete_collection || order.is_empty() {
            definition.state = "missing_collection".into();
            definition.detail =
                "Import a complete Traktor Track Collection to evaluate this rule.".into();
        } else if order.len() > *remaining {
            definition.state = "evaluation_limit".into();
            definition.detail =
                "The imported collection exceeds the Smartlist evaluation limit.".into();
        } else {
            *remaining -= order.len();
            let mut incomplete = false;
            for id in order {
                let Some(track) = tracks.get(id) else {
                    incomplete = true;
                    break;
                };
                match rule.evaluate(track) {
                    Some(true) => items.push(SourceTrack {
                        artwork_url: None,
                        source_url: None,
                        key: identity_hash(&[id]),
                        source_id: id.clone(),
                        title: track
                            .title
                            .clone()
                            .unwrap_or_else(|| "Unlisted track".into()),
                        artist: track.artist.clone(),
                        album: track.album.clone(),
                        duration_ms: track.duration_ms,
                        isrc: None,
                        location: track.location.clone(),
                    }),
                    Some(false) => {}
                    None => {
                        incomplete = true;
                        break;
                    }
                }
            }
            if incomplete {
                items.clear();
                definition.state = "insufficient_metadata".into();
                definition.detail =
                    "Some collection tracks lack fields required by this rule.".into();
            } else {
                definition.state = "materialized".into();
                definition.detail = "Evaluated against the imported collection in source order. Reimport to refresh.".into();
            }
        }
    }
    SourcePlaylist {
        key,
        legacy_key: None,
        name,
        items,
        smart: Some(definition),
    }
}
