use crate::store::Store;
use diesel::prelude::*;
use uuid::Uuid;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = crate::schema::user)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct User {
    id: String,
    email: String,
    password: String,
}

pub struct UserReturn {
    pub id: String,
    pub token: String,
}

impl Store {
    pub fn sign_up(
        &mut self,
        email: String,
        password: String,
    ) -> Result<UserReturn, diesel::result::Error> {
        let id = Uuid::new_v4();

        let user = User {
            id: id.to_string(),
            email: email,
            password: password,
        };

        diesel::insert_into(crate::schema::user::table)
            .values(&user)
            .returning(User::as_returning())
            .get_result(&mut self.connection)?;

        Ok(UserReturn {
            id: id.to_string(),
            token: String::from("token"),
        })
    }

    pub fn sign_in(
        &mut self,
        input_email: String,
        input_password: String,
    ) -> Result<UserReturn, diesel::result::Error> {
        use crate::schema::user::dsl::*;

        let found_user = user
            .filter(email.eq(input_email))
            .select(User::as_select())
            .first(&mut self.connection)?;

        if found_user.password != input_password {
            return Err(diesel::result::Error::NotFound);
        }

        Ok(UserReturn {
            id: found_user.id,
            token: String::from("token"),
        })
    }
}
