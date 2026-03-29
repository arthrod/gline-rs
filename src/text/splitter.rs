use crate::util::result::Result;
use super::token::Token;
use regex::Regex;


/// Word-level tokenization
pub trait Splitter {
    fn split(&self, input: &str, limit: Option<usize>) -> Result<Vec<Token>>;
}


/// Word-level tokenization implemented using regular expressions
pub struct RegexSplitter {
    regex: Regex,
}


impl RegexSplitter {

    pub fn new(regex: &str) -> Result<Self> {
        Ok(Self {
            regex: Regex::new(regex)?
        })
    }

}

impl Default for RegexSplitter {
    fn default() -> Self {
        const DEFAULT_REGEX: &str = "\\w+(?:[-_]\\w+)*|\\S";
        Self::new(DEFAULT_REGEX).unwrap() // safe unwrap (as regex is const and correct)
    }
}


impl Splitter for RegexSplitter {

    fn split(&self, input: &str, limit: Option<usize>) -> Result<Vec<Token>> {
        // Build byte→char offset map in one pass (O(n)) so we can convert
        // regex byte offsets to Unicode char offsets without O(n*m) cost.
        let byte_to_char: Vec<usize> = {
            let mut map = vec![0usize; input.len() + 1];
            let mut char_idx = 0;
            for (byte_idx, _) in input.char_indices() {
                map[byte_idx] = char_idx;
                char_idx += 1;
            }
            map[input.len()] = char_idx;
            map
        };

        let mut result = Vec::new();
        for m in self.regex.find_iter(input) {
            result.push(Token::new(byte_to_char[m.start()], byte_to_char[m.end()], m.as_str()));
            if let Some(limit) = limit {
                if result.len() >= limit {
                    break
                }
            }
        }
        Ok(result)
    }

}



#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_default_regex_splitter() -> Result<()> {
        let splitter = RegexSplitter::default();
        let tokens = splitter.split("This is an oh-yeah test", None)?;
        assert_eq!(tokens.len(), 5);
        let token = tokens.get(3).unwrap();
        assert_eq!(token.start(), 11);
        assert_eq!(token.end(), 18);
        assert_eq!(token.text(), "oh-yeah");
        Ok(())
    }

    #[test]
    fn test_unicode() -> Result<()> {
        let splitter = RegexSplitter::default();
        let tokens = splitter.split("Word with accents: éàèèçîù foo bar", None)?;
        assert_eq!(tokens.len(), 7);
        Ok(())
    }

    #[test]
    fn test_unicode_char_offsets() -> Result<()> {
        let splitter = RegexSplitter::default();
        // "é" is 2 bytes in UTF-8 but 1 char — offsets must be char-based
        let tokens = splitter.split("Oi é Pryscylla", None)?;
        assert_eq!(tokens.len(), 3);
        let pry = tokens.get(2).unwrap();
        assert_eq!(pry.text(), "Pryscylla");
        assert_eq!(pry.start(), 5);  // char offset, NOT byte offset 6
        assert_eq!(pry.end(), 14);   // char offset, NOT byte offset 15
        Ok(())
    }

    #[test]
    fn test_multibyte_accumulation() -> Result<()> {
        let splitter = RegexSplitter::default();
        // Each accented char is 2 bytes — offset shift accumulates
        let tokens = splitter.split("à é î word", None)?;
        let word = tokens.last().unwrap();
        assert_eq!(word.text(), "word");
        assert_eq!(word.start(), 6); // char offset (not byte offset 9)
        assert_eq!(word.end(), 10);  // char offset (not byte offset 13)
        Ok(())
    }

    #[test]
    fn test_limit() -> Result<()> {
        let splitter = RegexSplitter::default();
        let tokens = splitter.split("w1 w2 w3 w4 w5 w6 w7 w8 w9 w10", Some(5))?;
        assert_eq!(tokens.len(), 5);
        assert_eq!(tokens.get(4).unwrap().text(), "w5");
        Ok(())
    }
}