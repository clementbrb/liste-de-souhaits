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
