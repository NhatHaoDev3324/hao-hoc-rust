use axum::{Router, routing::get};

use crate::handlers::product::{
    create_product, delete_product, get_product_by_id, get_products, update_product,
};

pub fn routes() -> Router {
    Router::new()
        .route("/products", get(get_products).post(create_product))
        .route(
            "/products/{id}",
            get(get_product_by_id)
                .put(update_product)
                .delete(delete_product),
        )
}
