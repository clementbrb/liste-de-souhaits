use laravel::mail::Message;
use laravel::notification;

use crate::models::User;

pub struct LoginLink {
    pub url: String,
}

#[notification]
impl LoginLink {
    fn mail(&self, _user: &User) -> Message {
        Message::new()
            .subject("Ton lien de connexion Liste de Noël")
            .text(format!(
                "Clique sur le lien ci-dessous pour te connecter à la liste de Noël de la famille :\n\n{}\n\nCe lien expire dans 30 minutes. Si tu n'as pas demandé ce lien, ignore cet e-mail.",
                self.url
            ))
    }
}

pub struct GiftRemovedByOwner {
    pub owner_name: String,
    pub gift_name: String,
}

#[notification]
impl GiftRemovedByOwner {
    fn mail(&self, _user: &User) -> Message {
        Message::new()
            .subject("Un souhait que tu avais acheté a été retiré de la liste")
            .text(format!(
                "{} a supprimé le souhait « {} » de sa liste. Tu n'as donc plus besoin de l'acheter.",
                self.owner_name, self.gift_name
            ))
    }
}

pub struct NewChatMessage {
    pub gift_name: String,
    pub url: String,
}

#[notification]
impl NewChatMessage {
    fn mail(&self, _user: &User) -> Message {
        Message::new()
            .subject("Un membre de la famille cherche à te contacter anonymement")
            .text(format!(
                "Quelqu'un souhaite discuter de ton souhait « {} » sans que tu saches qui c'est.\n\nOuvre la conversation : {}\n\nRappel : la personne qui te contacte compte sur ton anonymat, ne lui donne aucun indice sur son identité.",
                self.gift_name, self.url
            ))
    }
}

pub struct RecapItem {
    pub gift_name: String,
    pub url: String,
}

pub struct UnreadMessagesRecap {
    pub items: Vec<RecapItem>,
}

#[notification]
impl UnreadMessagesRecap {
    fn mail(&self, _user: &User) -> Message {
        let lines = self
            .items
            .iter()
            .map(|item| format!("- « {} » : {}", item.gift_name, item.url))
            .collect::<Vec<_>>()
            .join("\n");

        Message::new()
            .subject("Récapitulatif de tes messages en attente")
            .text(format!(
                "Tu as {} message(s) non lu(s) sur tes conversations anonymes :\n\n{}",
                self.items.len(),
                lines
            ))
    }
}
