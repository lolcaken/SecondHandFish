fn main() {
    let book = shf_reference::four_book();
    println!(
        "{} positions, root value {}",
        book.len() / 5,
        *book.last().unwrap() as i8
    );
    std::fs::write("tablebases/four.bin", book).unwrap();
}
