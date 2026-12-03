use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Branding {
    #[env("APP_SUBTITLE")]
    pub subtitle: Option<String>,
}
