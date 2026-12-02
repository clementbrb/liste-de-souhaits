use laravel::time::{Dates, civil};

/// Date du prochain Noël (25 décembre), aujourd'hui inclus.
pub fn next_christmas() -> civil::Date {
    let today = laravel::time::today();
    let christmas = civil::date(today.year(), 12, 25);

    if today > christmas {
        civil::date(today.year() + 1, 12, 25)
    } else {
        christmas
    }
}

/// Nombre de jours restants avant le prochain Noël (0 le jour J).
pub fn days_until_next_christmas() -> i64 {
    laravel::time::today().diff_in_days(&next_christmas())
}
