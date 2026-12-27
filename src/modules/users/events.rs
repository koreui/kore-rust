use laravel::event::Event;

use crate::models::User;

#[derive(Event)]
pub struct UserCreated {
    pub user: User,
}

#[derive(Event)]
pub struct UserUpdated {
    pub user: User,
}

#[derive(Event)]
pub struct UserDeleted {
    pub user: User,
}
