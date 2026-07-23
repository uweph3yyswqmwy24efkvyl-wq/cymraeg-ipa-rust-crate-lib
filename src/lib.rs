//! Cymraeg (Cymraeg) to International Phonetic Alphabet (IPA) converter.
//!
//! This crate provides functionality to convert Cymraeg text into IPA notation,
//! handling the unique phonetic characteristics of the Cymraeg language.
//!
//! # Examples
//!
//! ```
//! use cymraeg_ipa_rust_crate::CymraegIpaConverter;
//!
//! let converter = CymraegIpaConverter::new();
//! let ipa = converter.convert("llan");
//! assert_eq!(ipa, "ɬan");
//! ```

use std::collections::HashMap;

/// A converter for transforming Cymraeg text into IPA notation.
pub struct CymraegIpaConverter {
    digraph_map: HashMap<String, String>,
    vowel_map: HashMap<char, Vec<String>>,
}

impl CymraegIpaConverter {
    /// Creates a new CymraegIpaConverter with default Cymraeg phonetic rules.
    pub fn new() -> Self {
        let mut digraph_map = HashMap::new();

        // Cymraeg digraphs - order matters for processing
        digraph_map.insert("ll".to_string(), "ɬ".to_string());
        digraph_map.insert("dd".to_string(), "ð".to_string());
        digraph_map.insert("ch".to_string(), "x".to_string());
        digraph_map.insert("th".to_string(), "θ".to_string());
        digraph_map.insert("ff".to_string(), "f".to_string());
        digraph_map.insert("ng".to_string(), "ŋ".to_string());
        digraph_map.insert("ph".to_string(), "f".to_string());
        digraph_map.insert("rh".to_string(), "r̥".to_string());

        let mut vowel_map = HashMap::new();

        // Vowels with both short and long forms
        vowel_map.insert('a', vec!["a".to_string(), "aː".to_string()]);
        vowel_map.insert('e', vec!["ɛ".to_string(), "eː".to_string()]);
        vowel_map.insert('i', vec!["ɪ".to_string(), "iː".to_string()]);
        vowel_map.insert('o', vec!["ɔ".to_string(), "oː".to_string()]);
        vowel_map.insert('u', vec!["ɪ".to_string(), "iː".to_string()]);
        vowel_map.insert('w', vec!["ʊ".to_string(), "uː".to_string(), "w".to_string()]);
        vowel_map.insert('y', vec!["ə".to_string(), "ɪ".to_string()]);

        // Accented vowels (long forms)
        vowel_map.insert('á', vec!["aː".to_string()]);
        vowel_map.insert('â', vec!["aː".to_string()]);
        vowel_map.insert('é', vec!["eː".to_string()]);
        vowel_map.insert('ê', vec!["eː".to_string()]);
        vowel_map.insert('í', vec!["iː".to_string()]);
        vowel_map.insert('î', vec!["iː".to_string()]);
        vowel_map.insert('ó', vec!["oː".to_string()]);
        vowel_map.insert('ô', vec!["oː".to_string()]);
        vowel_map.insert('ú', vec!["iː".to_string()]);
        vowel_map.insert('û', vec!["iː".to_string()]);
        vowel_map.insert('ẃ', vec!["uː".to_string()]);
        vowel_map.insert('ŵ', vec!["uː".to_string()]);
        vowel_map.insert('ý', vec!["ɪ".to_string()]);
        vowel_map.insert('ŷ', vec!["ɪ".to_string()]);

        Self {
            digraph_map,
            vowel_map,
        }
    }

    /// Converts Cymraeg text to IPA notation.
    ///
    /// # Arguments
    ///
    /// * `text` - The Cymraeg text to convert
    ///
    /// # Examples
    ///
    /// ```
    /// use cymraeg_ipa_rust_crate::CymraegIpaConverter;
    ///
    /// let converter = CymraegIpaConverter::new();
    /// assert_eq!(converter.convert("llan"), "ɬan");
    /// assert_eq!(converter.convert("ddraig"), "ðraɪɡ");
    /// assert_eq!(converter.convert("bach"), "bax");
    /// ```
    pub fn convert(&self, text: &str) -> String {
        let text = text.to_lowercase();
        let mut result = String::new();
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            let mut matched = false;

            // Check for digraphs (two-character combinations)
            if i + 1 < chars.len() {
                let digraph: String = chars[i..i+2].iter().collect();
                if let Some(ipa) = self.digraph_map.get(&digraph) {
                    result.push_str(ipa);
                    i += 2;
                    matched = true;
                }
            }

            if !matched {
                let ch = chars[i];

                // Handle accented vowels (always long)
                if let Some(ipa_variants) = self.vowel_map.get(&ch) {
                    if "áâéêíîóôúûẃŵýŷ".contains(ch) {
                        result.push_str(&ipa_variants[0]);
                    } else if ch == 'y' {
                        // 'y' is 'ɪ' in final syllables and monosyllables, 'ə' elsewhere
                        // Simplified: use 'ɪ' if it's in the last syllable
                        if self.is_final_syllable(i, &chars) {
                            result.push_str(&ipa_variants[1]); // ɪ
                        } else {
                            result.push_str(&ipa_variants[0]); // ə
                        }
                    } else {
                        // For unaccented vowels, use short form by default
                        result.push_str(&ipa_variants[0]);
                    }
                } else {
                    // Handle consonants
                    let ipa = self.convert_consonant(ch);
                    result.push_str(&ipa);
                }

                i += 1;
            }
        }

        result
    }

    /// Converts a single Cymraeg consonant to its IPA equivalent.
    fn convert_consonant(&self, ch: char) -> String {
        match ch {
            'b' => "b".to_string(),
            'c' => "k".to_string(),
            'd' => "d".to_string(),
            'f' => "v".to_string(),
            'g' => "ɡ".to_string(),
            'h' => "h".to_string(),
            'j' => "dʒ".to_string(),
            'l' => "l".to_string(),
            'm' => "m".to_string(),
            'n' => "n".to_string(),
            'p' => "p".to_string(),
            'r' => "r".to_string(),
            's' => "s".to_string(),
            't' => "t".to_string(),
            ' ' => " ".to_string(),
            _ => ch.to_string(),
        }
    }

    /// Converts Cymraeg text to IPA notation with detailed phonetic information.
    ///
    /// This method provides more detailed conversion by attempting to identify
    /// vowel length based on context (circumflex accent or word position).
    ///
    /// # Arguments
    ///
    /// * `text` - The Cymraeg text to convert
    ///
    /// # Examples
    ///
    /// ```
    /// use cymraeg_ipa_rust_crate::CymraegIpaConverter;
    ///
    /// let converter = CymraegIpaConverter::new();
    /// let ipa = converter.convert_detailed("tân");
    /// assert_eq!(ipa, "taːn");
    /// ```
    pub fn convert_detailed(&self, text: &str) -> String {
        let text_lower = text.to_lowercase();
        let mut result = String::new();
        let chars: Vec<char> = text_lower.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            let mut matched = false;

            // Check for digraphs
            if i + 1 < chars.len() {
                let digraph: String = chars[i..i+2].iter().collect();
                if let Some(ipa) = self.digraph_map.get(&digraph) {
                    result.push_str(ipa);
                    i += 2;
                    matched = true;
                }
            }

            if !matched {
                let ch = chars[i];

                // Handle vowels with length distinction
                if let Some(ipa_variants) = self.vowel_map.get(&ch) {
                    if "áéíóúẃý".contains(ch) {
                        // Accented vowels are always long
                        result.push_str(&ipa_variants[0]);
                    } else if ch == 'w' || ch == 'i' {
                        // Check if 'w' or 'i' is being used as consonant
                        let is_consonant = self.is_consonant_context(i, &chars);
                        if is_consonant && ch == 'w' {
                            result.push_str("w");
                        } else if is_consonant && ch == 'i' {
                            result.push_str("j");
                        } else {
                            result.push_str(&ipa_variants[0]);
                        }
                    } else {
                        result.push_str(&ipa_variants[0]);
                    }
                } else {
                    let ipa = self.convert_consonant(ch);
                    result.push_str(&ipa);
                }

                i += 1;
            }
        }

        result
    }

    /// Determines if a character at a given position is being used as a consonant.
    fn is_consonant_context(&self, pos: usize, chars: &[char]) -> bool {
        if pos == 0 {
            return true;
        }

        let prev = chars[pos - 1];
        let is_vowel = "aeiouyẃáéíóúý".contains(prev);

        if pos + 1 < chars.len() {
            let next = chars[pos + 1];
            let next_is_vowel = "aeiouyẃáéíóúý".contains(next);
            is_vowel && next_is_vowel
        } else {
            false
        }
    }

    /// Determines if a vowel is in the final syllable of a word.
    /// Simplified heuristic: checks if there are only consonants or spaces after this position.
    fn is_final_syllable(&self, pos: usize, chars: &[char]) -> bool {
        // Check remaining characters after this position
        for i in (pos + 1)..chars.len() {
            let ch = chars[i];
            // If we find another vowel, this is not the final syllable
            if "aeiouyẃáâéêíîóôúûŵý".contains(ch) {
                return false;
            }
        }
        true
    }
}

impl Default for CymraegIpaConverter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_digraph_ll() {
        let converter = CymraegIpaConverter::new();
        assert_eq!(converter.convert("llan"), "ɬan");
        assert_eq!(converter.convert("llanelli"), "ɬanɛɬɪ");
    }

    #[test]
    fn test_digraph_dd() {
        let converter = CymraegIpaConverter::new();
        assert_eq!(converter.convert("dd"), "ð");
        assert_eq!(converter.convert("dydd"), "dɪð");
    }

    #[test]
    fn test_digraph_ch() {
        let converter = CymraegIpaConverter::new();
        assert_eq!(converter.convert("bach"), "bax");
        assert_eq!(converter.convert("chi"), "xɪ");
    }

    #[test]
    fn test_vowels() {
        let converter = CymraegIpaConverter::new();
        assert_eq!(converter.convert("a"), "a");
        assert_eq!(converter.convert("e"), "ɛ");
        assert_eq!(converter.convert("i"), "ɪ");
        assert_eq!(converter.convert("o"), "ɔ");
        assert_eq!(converter.convert("y"), "ɪ"); // 'y' alone is in final syllable, so 'ɪ'
    }

    #[test]
    fn test_y_vowel_context() {
        let converter = CymraegIpaConverter::new();
        // 'y' in final syllable should be 'ɪ'
        assert_eq!(converter.convert("dyn"), "dɪn");
        // 'y' in non-final syllable should be 'ə' (in a word like 'ysgol')
        assert_eq!(converter.convert("ysbyty"), "əsbətɪ");
    }

    #[test]
    fn test_accented_vowels() {
        let converter = CymraegIpaConverter::new();
        assert_eq!(converter.convert("tán"), "taːn");
        assert_eq!(converter.convert("tŵr"), "tuːr");
    }

    #[test]
    fn test_common_words() {
        let converter = CymraegIpaConverter::new();
        assert_eq!(converter.convert("cymru"), "kəmrɪ");
        assert_eq!(converter.convert("cymraeg"), "kəmraɛɡ");
        assert_eq!(converter.convert("draig"), "draɪɡ");
        assert_eq!(converter.convert("castell"), "kastɛɬ");
    }

    #[test]
    fn test_digraph_ff() {
        let converter = CymraegIpaConverter::new();
        assert_eq!(converter.convert("ffenestr"), "fɛnɛstr");
    }

    #[test]
    fn test_consonant_f() {
        let converter = CymraegIpaConverter::new();
        assert_eq!(converter.convert("afon"), "avɔn");
    }

    #[test]
    fn test_case_insensitive() {
        let converter = CymraegIpaConverter::new();
        assert_eq!(converter.convert("Llan"), "ɬan");
        assert_eq!(converter.convert("LLAN"), "ɬan");
    }
}
