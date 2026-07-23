use cymraeg_ipa_rust_crate::CymraegIpaConverter;

fn main() {
    let converter = CymraegIpaConverter::new();

    println!("Cymraeg to IPA Converter Examples\n");
    println!("=================================\n");

    let examples = vec![
        ("llan", "Voiceless alveolar lateral fricative"),
        ("llanelli", "Town name with double ll"),
        ("dydd", "Word ending with dd"),
        ("bach", "Word with ch digraph"),
        ("cymru", "Wales"),
        ("cymraeg", "Cymraeg language"),
        ("draig", "Dragon"),
        ("ddraig", "The dragon (with mutation)"),
        ("castell", "Castle"),
        ("ffenestr", "Window"),
        ("tân", "Fire (with accent)"),
        ("tŵr", "Tower (with circumflex)"),
    ];

    for (cymraeg, description) in examples {
        let ipa = converter.convert(cymraeg);
        println!("Cymraeg: {:12} → IPA: {:12} ({})", cymraeg, ipa, description);
    }

    println!("\n\nInteractive Conversion:");
    println!("=======================");

    let custom_words = vec!["aberystwyth", "chwech", "gwlad", "rhyddid"];

    for word in custom_words {
        let ipa = converter.convert(word);
        println!("{:15} → {}", word, ipa);
    }
}
