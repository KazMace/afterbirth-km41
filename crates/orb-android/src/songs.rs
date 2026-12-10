//! The songs preloaded on Android: the demo songs of `tests/songs/shipped`, written to the
//! songs folder at the first start (generated list; one line per file).
//!
//! The public build (without the `bundled` feature) carries one song, the original program's
//! default song on the built-in kit, and no mods: the demo songs are their artists' work and
//! the mods are their makers'.

/// The public build's song: starts the app with something to play.
#[cfg(not(feature = "bundled"))]
pub const SONGS: &[(&str, &[u8])] = &[(
    "Default Song.rbs",
    include_bytes!("../../../tests/songs/shipped/ReBirth 1.0 Default Song.rbs"),
)];

/// The public build has no mods.
#[cfg(not(feature = "bundled"))]
pub const MODS: &[(&str, &[u8])] = &[];

#[cfg(feature = "bundled")]
pub const SONGS: &[(&str, &[u8])] = &[
    (
        "A Taste of Haste.rbs",
        include_bytes!("../../../tests/songs/shipped/A Taste of Haste.rbs"),
    ),
    (
        "Alloy Cowboy Resurrection.rbs",
        include_bytes!("../../../tests/songs/shipped/Alloy Cowboy Resurrection.rbs"),
    ),
    (
        "Calm.rbs",
        include_bytes!("../../../tests/songs/shipped/Calm.rbs"),
    ),
    (
        "Clodhopper.rbs",
        include_bytes!("../../../tests/songs/shipped/Clodhopper.rbs"),
    ),
    (
        "Fast Forward.rbs",
        include_bytes!("../../../tests/songs/shipped/Fast Forward.rbs"),
    ),
    (
        "Fonda Workout.rbs",
        include_bytes!("../../../tests/songs/shipped/Fonda Workout.rbs"),
    ),
    (
        "G-Spot.rbs",
        include_bytes!("../../../tests/songs/shipped/G-Spot.rbs"),
    ),
    (
        "Groove It Up a 2nd Time!.rbs",
        include_bytes!("../../../tests/songs/shipped/Groove It Up a 2nd Time!.rbs"),
    ),
    (
        "Metallicon City.rbs",
        include_bytes!("../../../tests/songs/shipped/Metallicon City.rbs"),
    ),
    (
        "Multiball Challenge.rbs",
        include_bytes!("../../../tests/songs/shipped/Multiball Challenge.rbs"),
    ),
    (
        "Mutilated Species II.rbs",
        include_bytes!("../../../tests/songs/shipped/Mutilated Species II.rbs"),
    ),
    (
        "RSI.rbs",
        include_bytes!("../../../tests/songs/shipped/RSI.rbs"),
    ),
    (
        "ReBirth 1.0 Default Song.rbs",
        include_bytes!("../../../tests/songs/shipped/ReBirth 1.0 Default Song.rbs"),
    ),
    (
        "Silent Default Song.rbs",
        include_bytes!("../../../tests/songs/shipped/Silent Default Song.rbs"),
    ),
    (
        "SuperNova.rbs",
        include_bytes!("../../../tests/songs/shipped/SuperNova.rbs"),
    ),
    (
        "TGV's KiloMix '98.rbs",
        include_bytes!("../../../tests/songs/shipped/TGV's KiloMix '98.rbs"),
    ),
    (
        "Trakka Rekka.rbs",
        include_bytes!("../../../tests/songs/shipped/Trakka Rekka.rbs"),
    ),
    (
        "Transfusion.rbs",
        include_bytes!("../../../tests/songs/shipped/Transfusion.rbs"),
    ),
];

/// The mods the preloaded songs use (MSM2: 4 songs, PBE2: 3, Metallicon: 1), from the
/// collection at https://github.com/pingw33n/rb-mods, written to the Mods folder at the first
/// start. The files are not in git (crates/orb-android/mods is ignored).
#[cfg(feature = "bundled")]
pub const MODS: &[(&str, &[u8])] = &[
    ("MSM2.rbm", include_bytes!("../mods/MSM2.rbm")),
    ("PBE2.rbm", include_bytes!("../mods/PBE2.rbm")),
    ("Metallicon.rbm", include_bytes!("../mods/Metallicon.rbm")),
];
