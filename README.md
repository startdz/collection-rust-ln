🧩 1. Sequence Collections

Koleksi berurutan menyimpan elemen dalam urutan tertentu dan biasanya mendukung akses indeks.
Tiga jenis utamanya:

Vec<T> (Vector)
Struktur data paling umum dan efisien untuk menyimpan daftar berurutan.
Disimpan secara kontigu di memori (seperti array dinamis).
Operasi:
Akses indeks cepat O(1).
Tambah di akhir (push, pop) cepat O(1) amortized.
Tambah/hapus di tengah lambat O(n) (karena perlu geser elemen).
Cocok untuk: sebagian besar kasus penggunaan list/array dinamis.

🔹 VecDeque<T> (Double-ended Queue)
Seperti Vec, tapi mendukung operasi efisien di kedua ujung.
Menggunakan buffer melingkar (ring buffer).
Operasi:
push_front, pop_front, push_back, pop_back semuanya O(1) amortized.
Akses indeks tetap cepat.
Cocok untuk: struktur data queue atau deque (misalnya antrian tugas).

🔹 LinkedList<T>
Implementasi doubly linked list.
Tiap elemen menyimpan pointer ke elemen sebelumnya dan berikutnya.
Operasi:
Tambah/hapus di awal/akhir O(1).
Traversal dan akses indeks lambat O(n).
Tidak disarankan untuk kebanyakan kasus karena overhead memori tinggi dan cache-unfriendly.
Cocok untuk: kasus khusus di mana sering memindahkan node antar list tanpa salin data.


🗺️ 2. Maps (Key–Value Collections)
Struktur data yang menyimpan pasangan kunci–nilai unik.

🔹 HashMap<K, V>
Menggunakan hashing untuk menyimpan dan mencari data.
Operasi dasar (insert, get, remove) rata-rata O(1).
Urutan elemen tidak terjamin (acak).
Kunci (K) harus mengimplementasikan Eq dan Hash.
Cocok untuk: lookup cepat berdasarkan kunci.

🔹 BTreeMap<K, V>
Implementasi berbasis balanced binary tree (B-Tree).
Operasi dasar (insert, get, remove) O(log n).
Elemen disimpan dalam urutan terurut (sorted) berdasarkan kunci.
Kunci (K) harus mengimplementasikan Ord.
Cocok untuk: data yang butuh urutan terjaga atau rentang pencarian (range query).


🧮 3. Sets (Unique Value Collections)
Struktur data yang hanya menyimpan elemen unik (tanpa duplikasi).

🔹 HashSet<T>
Didasarkan pada HashMap<T, ()>.
Operasi insert, contains, remove rata-rata O(1).
Urutan elemen acak (tidak terurut).
Cocok untuk: mengecek keanggotaan (membership) cepat.

🔹 BTreeSet<T>
Didasarkan pada BTreeMap<T, ()>.
Operasi O(log n).
Elemen disimpan terurut.
Mendukung operasi himpunan seperti union, intersection, range.
Cocok untuk: kebutuhan data unik yang terurut.

| Tipe            | Struktur Dasar | Urutan Terjaga | Kompleksitas        | Kelebihan                  | Kekurangan                         |
| --------------- | -------------- | -------------- | ------------------- | -------------------------- | ---------------------------------- |
| `Vec<T>`        | Array dinamis  | Ya             | `O(1)` akses indeks | Sederhana, cepat           | Lambat tambah di tengah            |
| `VecDeque<T>`   | Ring buffer    | Ya             | `O(1)` ujung        | Tambah/hapus depan cepat   | Tidak ideal untuk akses acak berat |
| `LinkedList<T>` | Linked list    | Ya             | `O(n)` akses        | Tambah/hapus di node cepat | Overhead pointer tinggi            |
| `HashMap<K,V>`  | Hash table     | Tidak          | `O(1)` avg.         | Lookup cepat               | Tidak terurut                      |
| `BTreeMap<K,V>` | B-Tree         | Ya             | `O(log n)`          | Data terurut               | Lebih lambat dari HashMap          |
| `HashSet<T>`    | Hash table     | Tidak          | `O(1)` avg.         | Elemen unik cepat          | Tidak terurut                      |
| `BTreeSet<T>`   | B-Tree         | Ya             | `O(log n)`          | Terurut, range query       | Lebih lambat dari HashSet          |


🔧 Kesimpulan:
Gunakan Vec sebagai default untuk koleksi berurutan, HashMap untuk pencarian cepat berbasis kunci, dan HashSet untuk kumpulan nilai unik.
Pilih versi BTree jika Anda membutuhkan data yang selalu terurut atau pencarian berdasarkan rentang.
VecDeque dan LinkedList lebih cocok untuk skenario antrian atau manipulasi di kedua ujung daftar.