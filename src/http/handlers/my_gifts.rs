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
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[validate(url, max_length(2000))]
    pub url: Option<String>,
    #[validate(one_of("neuf", "occasion"))]
    pub condition: Option<String>,
    #[validate(max_length(100))]
    pub price: Option<String>,
    #[validate(required, min_value(1), max_value(5))]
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
    let gifts = user
        .gifts()
        .filter(Gift::status.ne(Status::Received))
        .with(Gift::purchaser)
        .order_by(Gift::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render("MyGifts", props! { gifts }))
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

    inertia::flash("message", "Cadeau ajouté à ta liste.")?;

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

    inertia::flash("message", "Cadeau modifié.")?;

    Ok(redirect!(show))
}

pub async fn destroy(user: Authenticated<User>, gift: Gift) -> laravel::Result<Redirect> {
    laravel::abort_unless(gift.user_id == user.id, 404)?;

    // Si quelqu'un avait déjà acheté ce cadeau, on le prévient que l'achat est inutile.
    if gift.is_purchased() {
        if let Some(purchaser_id) = gift.purchased_by {
            if let Some(purchaser) = User::find(purchaser_id).await? {
                notification::to(&purchaser)
                    .send(GiftRemovedByOwner {
                        owner_name: user.name.clone(),
                        gift_name: gift.name.clone(),
                    })
                    .await?;
            }
        }
    }

    gift.delete().await?;

    inertia::flash("message", "Cadeau supprimé.")?;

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

    inertia::flash("message", "Cadeau marqué comme reçu. Merci !")?;

    Ok(redirect!(show))
}
