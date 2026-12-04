use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Condition, Gift, Status, User};

fn admin_email() -> String {
    std::env::var("ADMIN_EMAIL").unwrap_or_else(|_| "admin@famille.local".to_owned())
}

fn admin_name() -> String {
    std::env::var("ADMIN_NAME").unwrap_or_else(|_| "Administrateur".to_owned())
}

#[allow(clippy::too_many_arguments)]
async fn gift(
    owner: &User,
    name: &str,
    description: Option<&str>,
    url: Option<&str>,
    condition: Option<Condition>,
    price: Option<&str>,
    desire_level: i16,
    status: Status,
    purchaser: Option<&User>,
    purchased_days_ago: Option<i64>,
    received_days_ago: Option<i64>,
) -> laravel::Result<()> {
    let purchased_at: Option<Timestamp> = purchased_days_ago.map(|days| laravel::now().minus(days.days()).timestamp());
    let received_at: Option<Timestamp> = received_days_ago.map(|days| laravel::now().minus(days.days()).timestamp());

    Gift::update_or_create(
        Gift::user_id.eq(owner.id) & Gift::name.eq(name),
        create!(Gift {
            name,
            description,
            url,
            condition,
            price,
            desire_level,
            status,
            purchased_by: purchaser.map(|user| user.id),
            purchased_at,
            received_at,
            ..
        }),
    )
    .await?;

    Ok(())
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let _admin = User::update_or_create(
        User::email.eq(admin_email()),
        create!(User {
            name: admin_name(),
            is_admin: true,
            password: laravel::str::random(32),
            has_seen_tutorial: false,
            ..
        }),
    )
    .await?;

    let papa = User::update_or_create(
        User::email.eq("papa@famille.local"),
        create!(User {
            name: "Papa",
            is_admin: false,
            password: laravel::str::random(32),
            has_seen_tutorial: false,
            ..
        }),
    )
    .await?;

    let maman = User::update_or_create(
        User::email.eq("maman@famille.local"),
        create!(User {
            name: "Maman",
            is_admin: false,
            password: laravel::str::random(32),
            has_seen_tutorial: false,
            ..
        }),
    )
    .await?;

    let fiston = User::update_or_create(
        User::email.eq("fiston@famille.local"),
        create!(User {
            name: "Fiston",
            is_admin: false,
            password: laravel::str::random(32),
            has_seen_tutorial: false,
            ..
        }),
    )
    .await?;

    let tata = User::update_or_create(
        User::email.eq("tata@famille.local"),
        create!(User {
            name: "Tata",
            is_admin: false,
            password: laravel::str::random(32),
            has_seen_tutorial: false,
            ..
        }),
    )
    .await?;

    // --- Liste de Papa ---
    gift(
        &papa,
        "Vélo VTT rouge",
        Some("Taille L, roues 29 pouces"),
        Some("https://example.com/vtt-rouge"),
        Some(Condition::Neuf),
        Some("400-500 €"),
        5,
        Status::Available,
        None,
        None,
        None,
    )
    .await?;

    gift(
        &papa,
        "Coffret de bières artisanales",
        Some("6 bouteilles, brasseries françaises"),
        None,
        Some(Condition::Neuf),
        Some("25-35 €"),
        3,
        Status::Purchased,
        Some(&maman),
        Some(3),
        None,
    )
    .await?;

    gift(
        &papa,
        "Lampe de chevet",
        None,
        None,
        Some(Condition::Occasion),
        Some("10 €"),
        2,
        Status::Received,
        Some(&fiston),
        Some(10),
        Some(2),
    )
    .await?;

    // --- Liste de Maman ---
    gift(
        &maman,
        "Robot de cuisine",
        Some("Avec bol inox et fouet"),
        Some("https://example.com/robot-cuisine"),
        Some(Condition::Neuf),
        Some("150-200 €"),
        5,
        Status::Available,
        None,
        None,
        None,
    )
    .await?;

    gift(
        &maman,
        "Abonnement magazine de jardinage",
        None,
        None,
        None,
        Some("30 €/an"),
        3,
        Status::Purchased,
        Some(&papa),
        Some(1),
        None,
    )
    .await?;

    // --- Liste de Fiston ---
    gift(
        &fiston,
        "Casque gaming sans fil",
        None,
        Some("https://example.com/casque-gaming"),
        Some(Condition::Neuf),
        Some("80-120 €"),
        4,
        Status::Available,
        None,
        None,
        None,
    )
    .await?;

    gift(
        &fiston,
        "Poster encadré du film culte",
        None,
        None,
        Some(Condition::Occasion),
        Some("15-20 €"),
        2,
        Status::Received,
        Some(&tata),
        Some(8),
        Some(1),
    )
    .await?;

    // --- Liste de Tata (quelques souhaits générés aléatoirement) ---
    Gift::factory().count(3).for_(Gift::owner, &tata).create().await?;

    Ok(())
}
