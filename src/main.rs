use std::io::{self, Write};

mod ledger;
mod transaction;
mod test;

use crate::ledger::ledger::Ledger;
use crate::transaction::{transaction::Transaction, transaction::TransactionKind};

fn main() {
        let mut ledger = Ledger::new();

        let mut next_id: u8 = 1;

        loop {
        println!("\n=== MENU LEDGER ===");
        println!("1. Tambah Income");
        println!("2. Tambah Expense");
        println!("3. Lihat Balance");
        println!("4. Daftar Transaksi");
        println!("5. Keluar");
        print!("Pilih menu: ");


        let choice = read_input("Pilih menu: ");


        match choice.as_str() {
            "1" => {
                let _ = add_transaction(&mut ledger, &mut next_id, TransactionKind::Income);
            }
            "2" => {
                let _ = add_transaction(&mut ledger, &mut next_id, TransactionKind::Expense);
            }
            "3" => {
                let _ = balance(&ledger);
            }
            "4" => {
                let _ = list_transaction(&ledger);
            }
            "5" => {
                println!("Keluar...");
                break;
            }
            _ => println!("Pilihan tidak valid"),
        }

        
    }

}

fn add_transaction(ledger: &mut ledger::ledger::Ledger, next_id: &mut u8, kind: TransactionKind) -> io::Result<()> {
    let amount_input = read_input("Masukkan jumlah: ");

    let amount: i64 = match amount_input.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("Jumlah harus angka");

            return Ok(());
        }
    };

    let note = read_input("Masukkan catatan: ");

    match Transaction::new(*next_id, amount, kind, note) {
        Ok(tx) => match ledger.add_transaction(tx) {
            Ok(()) => {
                *next_id += 1;
                println!("Transaksi berhasil ditambahkan");
            }
            Err(e) => {
                println!("Gagal tambah transaksi: {:?}", e);
            }
        },
        Err(e) => println!("Transaksi invalid: {:?}", e),
    }

    Ok(())

}

fn balance(ledger: &Ledger)  -> io::Result<()> {
    println!("Balance: {}", ledger.balance());
    Ok(())
}

fn list_transaction(ledger: &Ledger) -> io::Result<()> {
    println!("Daftar Transaksi:");
    for tx in ledger.list_transactions() {
        println!("{}", tx.transaction_info());
    }
    Ok(())
}

fn read_input(prompt: &str) -> String {
        print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    return input.trim().to_string()

}
