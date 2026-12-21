//! Pure-Rust chemistry coaching tracks, study-plan builder, and listing metadata
//! for Chemistry Classes by Supratim Sir (Chemquest), Durgapur.
//! Listing details are from Google Maps; syllabus track cards are SAMPLE modules.

pub const NAME: &str =
    "Chemistry Classes by Supratim Sir for Boards JEE Main and Advanced NEET UG (Chemquest)";
pub const SHORT_NAME: &str = "Chemquest — Chemistry Classes by Supratim Sir";
pub const CATEGORY: &str = "Education center";
pub const ADDRESS: &str =
    "IQ City, Medical college and Hospital, MC2 2B, Durgapur, West Bengal 713205";
pub const PLUS_CODE: &str = "H89P+2P Durgapur, West Bengal";
pub const PHONE: &str = "094340 08713";
pub const MAPS_URL: &str = "https://maps.app.goo.gl/8ZhAqS4ZXF65EsmUA";
pub const HERO_IMAGE: &str = "assets/classroom-960.jpg";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Boards (XI-XII)",
    "JEE Main & Adv.",
    "NEET UG",
    "Lab & Mock Tests",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackItem {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const TRACKS: &[TrackItem] = &[
    TrackItem {
        id: 1,
        name: "CBSE, ISC & WBCHSE Class XI-XII Boards",
        category: "Boards (XI-XII)",
        note: "Concept-first board preparation with structured notes and previous-year papers.",
    },
    TrackItem {
        id: 2,
        name: "NCERT Line-by-Line & Organic Conversions",
        category: "Boards (XI-XII)",
        note: "Named reactions, mechanisms, and high-scoring board-exam answer writing.",
    },
    TrackItem {
        id: 3,
        name: "Physical Chemistry Numericals & Kinetics",
        category: "JEE Main & Adv.",
        note: "Thermodynamics, electrochemistry, equilibrium, and JEE Advanced problem drills.",
    },
    TrackItem {
        id: 4,
        name: "Inorganic P-Block, VSEPR & Coordination",
        category: "JEE Main & Adv.",
        note: "Bent's rule, Drago's rule, hybridization geometry, and crystal field theory.",
    },
    TrackItem {
        id: 5,
        name: "NEET UG NCERT Organic & Biomolecules",
        category: "NEET UG",
        note: "Fast reaction mapping, GOC acidity/basicity trends, and NCERT exceptions.",
    },
    TrackItem {
        id: 6,
        name: "NEET High-Yield Assertion-Reason Drills",
        category: "NEET UG",
        note: "Timed 45-question accuracy sprints tailored for medical entrance ranks.",
    },
    TrackItem {
        id: 7,
        name: "Weekly Chapter Tests & Doubt Clearing",
        category: "Lab & Mock Tests",
        note: "Small-batch feedback sessions to close conceptual gaps immediately.",
    },
    TrackItem {
        id: 8,
        name: "Full-Syllabus Mock Tests & Rank Analysis",
        category: "Lab & Mock Tests",
        note: "Cumulative OMR/CBT mock evaluations across Boards, JEE, and NEET patterns.",
    },
];

/// Filters chemistry tracks by category ("All" or empty returns all) and search query.
pub fn filter_tracks(category: &str, query: &str) -> Vec<&'static TrackItem> {
    let q = query.trim().to_ascii_lowercase();
    TRACKS
        .iter()
        .filter(|t| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || t.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            t.name.to_ascii_lowercase().contains(&q)
                || t.category.to_ascii_lowercase().contains(&q)
                || t.note.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching chemistry tracks.
pub fn tracks_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_tracks(category, query)
        .iter()
        .map(|t| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                t.id,
                esc(t.name),
                esc(t.category),
                esc(t.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Counts unique valid track IDs in a comma-separated study-plan list.
pub fn checklist_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if TRACKS.iter().any(|t| t.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

/// Returns `{"count":N}` for the given comma-separated study-plan IDs.
pub fn checklist_summary_json(ids_csv: &str) -> String {
    format!("{{\"count\":{}}}", checklist_count(ids_csv))
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns verified Google Maps listing metadata as JSON.
pub fn listing_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"short_name\":\"{}\",\"category\":\"{}\",\"address\":\"{}\",\"plus_code\":\"{}\",\"phone\":\"{}\",\"maps_url\":\"{}\",\"hero_image\":\"{}\"}}",
        esc(NAME),
        esc(SHORT_NAME),
        esc(CATEGORY),
        esc(ADDRESS),
        esc(PLUS_CODE),
        esc(PHONE),
        esc(MAPS_URL),
        esc(HERO_IMAGE)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_list() {
        assert_eq!(filter_tracks("All", "").len(), TRACKS.len());
        assert_eq!(filter_tracks("", "").len(), TRACKS.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_tracks("boards (xi-xii)", "").len(), 2);
        assert_eq!(filter_tracks("JEE MAIN & ADV.", "").len(), 2);
        assert_eq!(filter_tracks("NEET UG", "").len(), 2);
        assert_eq!(filter_tracks("Lab & Mock Tests", "").len(), 2);
        assert_eq!(filter_tracks("All", "vsepr").len(), 1);
        assert!(filter_tracks("NEET UG", "vsepr").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for t in TRACKS {
            assert_eq!(TRACKS.iter().filter(|x| x.id == t.id).count(), 1);
        }
    }

    #[test]
    fn checklist_counts_valid_unique_ids() {
        assert_eq!(checklist_count("1,4,4,8"), 3);
        assert_eq!(checklist_count("99,bad,,2"), 1);
        assert_eq!(checklist_count(""), 0);
        assert_eq!(checklist_summary_json("3,5"), "{\"count\":2}");
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("JEE Main & Adv."));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }

    #[test]
    fn listing_details_from_maps() {
        let meta = listing_meta_json();
        assert!(meta.contains("Chemquest"));
        assert!(meta.contains("094340 08713"));
        assert!(meta.contains("H89P+2P"));
        assert!(meta.contains("assets/classroom-960.jpg"));
        assert!(ADDRESS.contains("MC2 2B") && ADDRESS.contains("713205"));
        assert!(MAPS_URL.starts_with("https://maps.app.goo.gl/"));
    }
}
