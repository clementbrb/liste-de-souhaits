use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct MemberForm {
    #[validate(
        required.message("Le :attribute est obligatoire."),
        max_length(255).message("Le :attribute ne doit pas dépasser :max caractères."),
        label = "nom"
    )]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("L':attribute est obligatoire."),
        email.message("L':attribute doit être une adresse e-mail valide."),
        max_length(255).message("L':attribute ne doit pas dépasser :max caractères."),
        unique(User::email).message("Cette :attribute est déjà utilisée par un autre membre."),
        label = "adresse e-mail"
    )]
    pub email: String,
    #[serde(default)]
    pub is_admin: bool,
}

pub async fn show() -> laravel::Result<Page> {
    let mut members = User::all().await?;
    members.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(inertia::render("Admin/Members", props! { members }))
}

pub async fn store(Valid(form): Valid<MemberForm>) -> laravel::Result<Redirect> {
    create!(User {
        name: &form.name,
        email: &form.email,
        is_admin: form.is_admin,
        has_seen_tutorial: false,
        // Aucun mot de passe : la connexion se fait par lien magique.
        password: laravel::str::random(32),
    })
    .await?;

    inertia::flash(
        "message",
        "Membre ajouté. Il recevra un lien de connexion à cette adresse e-mail.",
    )?;

    Ok(redirect!(show))
}

pub async fn toggle_admin(Authenticated(me): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    if user.id == me.id {
        laravel::abort!(403, "Tu ne peux pas modifier ton propre rôle.");
    }

    let mut user = user;
    update!(user {
        is_admin: !user.is_admin
    })
    .await?;

    Ok(redirect!(show))
}

pub async fn destroy(Authenticated(me): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    if user.id == me.id {
        laravel::abort!(403, "Tu ne peux pas te supprimer toi-même.");
    }

    user.delete().await?;

    inertia::flash("message", "Membre supprimé.")?;

    Ok(redirect!(show))
}
