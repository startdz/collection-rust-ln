use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, LinkedList, VecDeque};

fn main() {
    contoh_vector();
    contoh_vector_deque();
    contoh_linkedlist();
    contoh_hashmap();
    contoh_btreemap();
    contoh_hashset();
    contoh_btreeset();
}

fn contoh_vector() {
    println!("1a. VECTOR -----");
    let mut names: Vec<String> = Vec::<String>::new();
    names.push(String::from("Fuad"));
    names.push(String::from("Jabbar"));
    names.push(String::from("Dzakwan"));
    for name in &names {
        println!("{name}");
    }
}

fn contoh_vector_deque() {
    println!("2a. VECDEQUE -----");
    let mut names: VecDeque<String> = VecDeque::new();
    names.push_back(String::from("Fuad"));
    names.push_back(String::from("Jabbar"));
    names.push_front(String::from("Dzakwan"));
    for name in names {
        println!("{name}");
    }
}

fn contoh_linkedlist() {
    println!("3a. LINKEDLIST -----");
    let mut names: LinkedList<String> = LinkedList::new();
    names.push_back(String::from("Fuad"));
    names.push_back(String::from("Jabbar"));
    names.push_front(String::from("Dzakwan"));
    for name in names {
        println!("{name}");
    }
}

fn contoh_hashmap() {
    println!("1b. HASHMAP -----");
    let mut map: HashMap<String, String> = HashMap::new();
    map.insert(String::from("name"), String::from("Fuad"));
    map.insert(String::from("age"), String::from("24"));

    let name = map.get("name");
    let age = map.get("age");

    println!("Name: {}", name.unwrap());
    println!("age: {}", age.unwrap());
}

fn contoh_btreemap() {
    println!("2b. BTREEMAP -----");
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    map.insert(String::from("name"), String::from("Fuad"));
    map.insert(String::from("age"), String::from("24"));
    map.insert(String::from("country"), String::from("Germany"));

    for entry in map {
        println!("{}: {}", entry.0, entry.1);
    }
}

fn contoh_hashset() {
    println!("3a. HASHSET -----");
    let mut set: HashSet<String> = HashSet::new();
    set.insert(String::from("Fuad"));
    set.insert(String::from("Fuad"));
    set.insert(String::from("Jabbar"));
    set.insert(String::from("Jabbar"));
    set.insert(String::from("Dzakwan"));
    set.insert(String::from("Dzakwan"));

    for name in set {
        println!("{name}");
    }
}

fn contoh_btreeset() {
    println!("3b. BTREESET -----");
    let mut set: BTreeSet<String> = BTreeSet::new();
    set.insert(String::from("Fuad"));
    set.insert(String::from("Fuad"));
    set.insert(String::from("Jabbar"));
    set.insert(String::from("Jabbar"));
    set.insert(String::from("Dzakwan"));
    set.insert(String::from("Dzakwan"));

    for name in set {
        println!("{name}");
    }
}

// Collection
// pada array, namun Array itu tidak bisa berkembang ukurannya
// Untungnya Rust menyediakan tipe data Collection, jumlah data di Collection bisa berkembang, selain itu Collection disimpan di Heap, bukan di Stack seperti Array
// Sebelumnya tipe data String juga termasuk Collection, yaitu collection of characters
// Tapi di materi ini kita akan bahas tipe Collection selain String

// Tipe Data Collection
// Secara garis besar, tipe data Sequence di Rust dibagi menjadi 3
// Sequences, yaitu tipe data Collection yang memiliki index
// Maps, yaitu tipe data Collection berupa key-value
// Sets, yaitu tipe data Collection unique yang tidak memiliki index

// 1. Sequence
// Sequence adalah tipe data Collection mirip seperti array, dia memiliki index
// Rust menyediakan beberapa tipe data Sequence, dan bisa digunakan sesuai kebutuhan kita
// Vec (Vector)
// VecDeque
// LinkedList

// 1a. Vector
// Vector merupakan sequence yang urutannya sesuai dengan yang kita inginkan
// Menambah data ke Vector dilakukan dibagian belakang
// Cocok untuk implementasi Stack (Tumpukan), Last In First Out

// 2a. VecDec
// VecDeque sebenarnya mirip seperti Vector
// Yang membedakan adalah dia memiliki kemampuan menambah data di depan (head) dan dibelakang (end)
// Sehingga VecDeque juga cocok digunakan untuk implementasi Queue (Antrian), First In First Out

// 3a. LinkedList
// merupakan implementasi Sequence menggunakan struktur data Linked List
// Struktur data LinkedList sangat efisian untuk penambahkan dan pengurangan data, oleh karena itu sangat cocok ketika kita butuh Sequence yang tidak terprediksi ukurannya
// Namun perlu diperhatikan, performa Linked List tidak sebaik Vector ketika mengakses data menggunakan index, oleh karena itu Linked List tidak memiliki fitur untuk mengakses data menggunakan index

// 2. Maps
// Map merupakan jenis Collection yang berisi key-value
// Berbeda dengan Sequence yang index nya menggunakan number, pada Map, kita bebas menentukan tipe key
// Key itu unik, artinya jika kita memasukkan data ke Map dengan key value yang sama, secara otomatis itu artinya operasi replace (mengganti)

// HashMap dan BTreeMap
// Rust memiliki dua implementasi Map, yaitu HashMap dan BTreeMap
// Perbedaan yang mencolok adalah pada BTreeMap, key akan diurutkan
// Dan karena pada HashMap tidak akan diurutkan, oleh karena itu operasi untuk memasukkan data di HashMap lebih cepat dibanding BTreeMap, namun urutan key tidak bisa dijamin urutannya sama sekali

// 3. Sets
// Set merupakan tipe data Collection dimana data di dalam Set tidak boleh duplikat (tidak boleh sama)
// Jika kita memasukkan data ke dalam Set dengan data yang sudah ada di dalam Set, secara otomatis data tidak akan diterima
// Set tidak seperti Sequence, data di Set tidak bisa diakses menggunakan index

// HashSet dan BTreeSet
// Sama seperti Map, Set memiliki dua implementasi di Rust, yaitu HashSet dan BTreeSet
// HashSet tidak menjamin urutan data, karena tujuan HashSet adalah memastikan tidak ada data duplikat secara cepat
// BTreeSet selain memastikan tidak ada data duplikat, juga mengurutkan data di dalam Set nya, oleh karena itu performanya lebih lambat dari HashSet karena perlu mengurutkan data setiap kita menambah data ke BTreeSet
