use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::notification;
use laravel::prelude::*;

use crate::models::{Condition, Gift, Status, User};
use crate::notifications::GiftRemovedByOwner;

#[laravel::input]
#[validate(authenticated)]
pub struct GiftForm {
    #[validate(
        required.message("Le :attribute est obligatoire."),
        max_length(255).message("Le :attribute ne doit pas dépasser :max caractères."),
        label = "nom"
    )]
    pub name: String,
    #[validate(
        max_length(2000).message("La :attribute ne doit pas dépasser :max caractères."),
        label = "description"
    )]
    pub description: Option<String>,
    #[validate(
        url.message("Le :attribute doit être une URL valide (https://...)."),
        max_length(2000).message("Le :attribute ne doit pas dépasser :max caractères."),
        label = "lien"
    )]
    pub url: Option<String>,
    #[validate(
        one_of("neuf", "occasion").message("La :attribute doit être « neuf » ou « occasion »."),
        label = "condition"
    )]
    pub condition: Option<String>,
    #[validate(
        max_length(100).message("Le :attribute ne doit pas dépasser :max caractères."),
        label = "prix"
    )]
    pub price: Option<String>,
    #[validate(
        required.message("Le :attribute est obligatoire."),
        min_value(1).message("Le :attribute doit être au moins :min."),
        max_value(5).message("Le :attribute doit être au plus :max."),
        invalid = "Le :attribute doit être un nombre entier.",
        label = "niveau d'envie"
    )]
    pub desire_level: i16,
}

impl GiftForm {
    fn condition(&self) -> Option<Condition> {
        match self.condition.as_deref() {
            Some("neuf") => Some(Condition::Neuf),
            Some("occasion") => Some(Condition::Occasion),
            _ => None,
        }
    }
}

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id;

    Ok(inertia::render(
        "MyGifts",
        props! {
            // Listes chargées à part : le front affiche un skeleton entre-temps.
            gifts => inertia::defer(async move || -> laravel::Result<Vec<Gift>> {
                // On ne divulgue aucun achat : les souhaits achetés restent indiscernables des autres.
                let mut gifts = Gift::query()
                    .filter(Gift::user_id.eq(user_id))
                    .filter(Gift::status.ne(Status::Received))
                    .with(Gift::conversation)
                    .order_by(Gift::created_at.desc())
                    .get()
                    .await?;

                for gift in &mut gifts {
                    gift.purchased_by = None;
                    gift.purchased_at = None;
                }

                Ok(gifts)
            }),
            received_gifts => inertia::defer(async move || {
                Gift::query()
                    .filter(Gift::user_id.eq(user_id))
                    .filter(Gift::status.eq(Status::Received))
                    .with(Gift::conversation)
                    .order_by(Gift::received_at.desc())
                    .get()
                    .await
            }),
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<GiftForm>) -> laravel::Result<Redirect> {
    create!(user.gifts() {
        name: &form.name,
        description: form.description.clone(),
        url: form.url.clone(),
        condition: form.condition(),
        price: form.price.clone(),
        desire_level: form.desire_level,
        status: Status::Available,
    })
    .await?;

    inertia::flash("message", "Souhait ajouté à ta liste.")?;

    Ok(redirect!(show))
}

pub async fn update(user: Authenticated<User>, gift: Gift, Valid(form): Valid<GiftForm>) -> laravel::Result<Redirect> {
    laravel::abort_unless(gift.user_id == user.id, 404)?;

    let mut gift = gift;

    update!(gift {
        name: &form.name,
        description: form.description.clone(),
        url: form.url.clone(),
        condition: form.condition(),
        price: form.price.clone(),
        desire_level: form.desire_level,
    })
    .await?;

    inertia::flash("message", "Souhait modifié.")?;

    Ok(redirect!(show))
}

pub async fn destroy(user: Authenticated<User>, gift: Gift) -> laravel::Result<Redirect> {
    laravel::abort_unless(gift.user_id == user.id, 404)?;

    // Si quelqu'un avait déjà acheté ce souhait, on le prévient que l'achat est inutile.
    if gift.is_purchased()
        && let Some(purchaser_id) = gift.purchased_by
        && let Some(purchaser) = User::find(purchaser_id).await?
    {
        notification::to(&purchaser)
            .send(GiftRemovedByOwner {
                owner_name: user.name.clone(),
                gift_name: gift.name.clone(),
            })
            .await?;
    }

    gift.delete().await?;

    inertia::flash("message", "Souhait supprimé.")?;

    Ok(redirect!(show))
}

pub async fn mark_received(user: Authenticated<User>, gift: Gift) -> laravel::Result<Redirect> {
    laravel::abort_unless(gift.user_id == user.id, 404)?;

    let mut gift = Gift::query()
        .filter(Gift::id.eq(gift.id) & Gift::status.ne(Status::Received))
        .first_or_fail()
        .await?;

    update!(gift {
        status: Status::Received,
        received_at: laravel::now(),
    })
    .await?;

    inertia::flash("message", "Souhait marqué comme reçu. Merci !")?;

    Ok(redirect!(show))
}
