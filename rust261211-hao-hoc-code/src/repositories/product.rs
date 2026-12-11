use std::{
    collections::BTreeMap,
    sync::{LazyLock, Mutex},
};

use crate::model::product::{Product, ProductInput};

struct Catalog {
    products: BTreeMap<u32, Product>,
    next_id: u64,
}

static CATALOG: LazyLock<Mutex<Catalog>> = LazyLock::new(|| {
    let seed = [
        ("Product 1", "This is product 1", 9.99),
        ("Keyboard", "Compact mechanical keyboard", 59.99),
        ("Mouse", "Wireless optical mouse", 24.99),
        ("Monitor", "24-inch IPS display", 149.00),
        ("Headphones", "Over-ear wired headphones", 39.99),
        ("Webcam", "1080p USB webcam", 34.99),
        ("USB-C Hub", "Six-port adapter", 29.99),
        ("Laptop Stand", "Adjustable aluminum stand", 32.50),
        ("Desk Lamp", "Dimmable LED lamp", 22.00),
        ("SSD", "1 TB external drive", 89.99),
    ];
    let products = seed
        .into_iter()
        .zip(1..)
        .map(|((name, description, price), id)| {
            (
                id,
                Product {
                    id,
                    name: name.into(),
                    description: description.into(),
                    price,
                },
            )
        })
        .collect();
    Mutex::new(Catalog {
        products,
        next_id: seed.len() as u64 + 1,
    })
});

pub fn find_all() -> Vec<Product> {
    CATALOG.lock().unwrap().products.values().cloned().collect()
}

pub fn find_by_id(id: u32) -> Option<Product> {
    CATALOG.lock().unwrap().products.get(&id).cloned()
}

pub fn insert(input: ProductInput) -> Option<Product> {
    let mut catalog = CATALOG.lock().unwrap();
    let id = u32::try_from(catalog.next_id).ok()?;
    catalog.next_id += 1;
    let product = input.into_product(id);
    catalog.products.insert(id, product.clone());
    Some(product)
}

pub fn update(id: u32, input: ProductInput) -> Option<Product> {
    let mut catalog = CATALOG.lock().unwrap();
    let product = catalog.products.get_mut(&id)?;
    *product = input.into_product(id);
    Some(product.clone())
}

pub fn delete(id: u32) -> bool {
    CATALOG.lock().unwrap().products.remove(&id).is_some()
}
