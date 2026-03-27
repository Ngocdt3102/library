#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    symbol_short, Address, Env, Symbol, String,
    vec, IntoVal
};

#[contract]
pub struct BookMarket;

#[contracttype]
#[derive(Clone)]
pub struct Book {
    pub id: u32,
    pub title: String,
    pub seller: Address,
    pub price: i128,
}

const BOOK_COUNT: Symbol = symbol_short!("COUNT");

fn book_key(id: u32) -> u32 {
    id
}

#[contractimpl]
impl BookMarket {

    // 📚 Đăng sách
    pub fn list_book(env: Env, seller: Address, title: String, price: i128) {
        seller.require_auth();

        let mut count: u32 = env.storage().instance().get(&BOOK_COUNT).unwrap_or(0);

        count += 1;

        let book = Book {
            id: count,
            title,
            seller,
            price,
        };

        env.storage().instance().set(&book_key(count), &book);
        env.storage().instance().set(&BOOK_COUNT, &count);
    }

    // 💰 Mua sách
    pub fn buy_book(
        env: Env,
        buyer: Address,
        book_id: u32,
        token: Address,
    ) {
        buyer.require_auth();

        let key = book_key(book_id);

        let book: Book = env.storage().instance().get(&key).unwrap();

        env.invoke_contract::<()>(
            &token,
            &symbol_short!("transfer"),
            vec![
                &env,
                buyer.into_val(&env),
                book.seller.into_val(&env),
                book.price.into_val(&env),
            ],
        );

        env.storage().instance().remove(&key);
    }

    // 🔍 Xem sách
    pub fn get_book(env: Env, book_id: u32) -> Book {
        env.storage().instance().get(&book_key(book_id)).unwrap()
    }
}