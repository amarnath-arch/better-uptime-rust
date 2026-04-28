use crate::store::Store;
use diesel::prelude::*;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = crate::schema::website)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Website {
    pub id: i32,
    pub url: String,
    pub user_id: String,
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = crate::schema::website)]
struct NewWebsite {
    url: String,
    user_id: String,
}

impl Store {
    pub fn create_website(
        &mut self,
        url: String,
        user_id: String,
    ) -> Result<i32, diesel::result::Error> {
        let new_website = NewWebsite { url, user_id };

        let created_website = diesel::insert_into(crate::schema::website::table)
            .values(&new_website)
            .returning(Website::as_returning())
            .get_result(&mut self.connection)?;

        Ok(created_website.id)
    }

    pub fn get_website(&mut self, website_id: i32) -> Result<Website, diesel::result::Error> {
        use crate::schema::website::dsl::*;

        let found_website = website
            .filter(id.eq(website_id))
            .select(Website::as_select())
            .first(&mut self.connection)?;

        Ok(found_website)
    }
}
