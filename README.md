A benchmark of different "Mutual exclusion" locks throughput for an extremely short critical section under heavy contention by varying the number of threads on a 4 core (2 threads per core) x86_64 linux machine. A shorter critical is perfect for benchmarking as it would add more overhead and more contention on the shared bool.

In this process of benchmarking different locks, I also implemented a lock (`better::SpinLock`), by following the best practices I could think of and by reading some of the crossbeam_utils code. The corretness of this implemenation is checked using `loom` and `miri`. (use `RUSTFLAGS="--cfg loom" cargo test --release loom_` and `cargo miri t` to test the correctness of this lock)

Summary of results:
* The `better::SpinLock` (which tries to balance spinning and yielding) performs better than all the other locks. On increasing the number of threads the performance impact is less as compared to other locks.
* `futex::Mutex` (which comes straight from the Atomics and Locks book my Mara Bos) and `std::sync::Mutex` are very close to each other but, `futex::Mutex` wins everytime. Both of these implementation use the futex system call and are not very far away from our `better::SpinLock`.
* `bad::SpinLock` (which just spins continously) and `ticket::TicketLock` (tries to add fairness) are quite bad. `ticket::TicketLock` gets extremely poor as the number of threads increase.

Inspiration and benchmarking code for testing comes from https://matklad.github.io/2020/01/04/mutexes-are-faster-than-spinlocks.html.

To run the test locally run `$ cargo r --release 8 1 10000 100` (where `8` are the number of threads, `1` are the number of locks, `10000` are the number of operations and `100` are the number of rounds).

Each lock performs `n` number of operations (counter increments) `m` number of times and we compute the average, min and max for that.

## Results

```
levi@rustop:~/Desktop/rust-lang/gradually$ cargo r --release 2 1 10000 100

better::SpinLock     avg 752.197µs    min 331.259µs    max 892.048µs   
futex::Mutex         avg 3.042514ms   min 1.382142ms   max 3.568459ms  
std::sync::Mutex     avg 3.518796ms   min 2.77344ms    max 4.096514ms  
bad::SpinLock        avg 1.863699ms   min 820.68µs     max 2.557079ms  
ticket::TicketLock   avg 4.434298ms   min 2.897722ms   max 6.003837ms
```

```
levi@rustop:~/Desktop/rust-lang/gradually$ cargo r --release 4 1 10000 100

better::SpinLock     avg 1.300064ms   min 658.398µs    max 1.551863ms  
futex::Mutex         avg 5.891915ms   min 4.28618ms    max 6.896585ms  
std::sync::Mutex     avg 8.109374ms   min 4.441482ms   max 10.351834ms 
bad::SpinLock        avg 10.663474ms  min 5.706175ms   max 14.802497ms 
ticket::TicketLock   avg 99.142344ms  min 60.65255ms   max 112.083737ms
```

```
levi@rustop:~/Desktop/rust-lang/gradually$ cargo r --release 8 1 10000 100

better::SpinLock     avg 2.517272ms   min 1.063312ms   max 2.913749ms  
futex::Mutex         avg 13.211178ms  min 11.087001ms  max 15.206559ms 
std::sync::Mutex     avg 17.111176ms  min 15.09787ms   max 19.10241ms  
bad::SpinLock        avg 24.914389ms  min 16.288735ms  max 32.927964ms 
ticket::TicketLock   avg 155.007062ms min 126.281435ms max 197.717484ms
```

```
levi@rustop:~/Desktop/rust-lang/gradually$ cargo r --release 16 1 10000 100

better::SpinLock     avg 4.978861ms   min 4.164194ms   max 9.741144ms  
futex::Mutex         avg 25.885687ms  min 22.595237ms  max 28.052146ms 
std::sync::Mutex     avg 33.996021ms  min 29.768713ms  max 37.041751ms 
bad::SpinLock        avg 84.511653ms  min 36.205699ms  max 137.845671ms
ticket::TicketLock   avg 654.765994ms min 512.48609ms  max 925.533863ms
```

```
levi@rustop:~/Desktop/rust-lang/gradually$ cargo r --release 32 1 10000 100

better::SpinLock     avg 10.557452ms  min 5.374431ms   max 12.212532ms 
futex::Mutex         avg 48.255699ms  min 29.684415ms  max 53.603705ms 
std::sync::Mutex     avg 65.181828ms  min 60.759149ms  max 68.917547ms 
bad::SpinLock        avg 177.503222ms min 115.383932ms max 256.040837ms
ticket::TicketLock   avg 3.202783839s min 2.776273896s max 4.960568713s
```

```
levi@rustop:~/Desktop/rust-lang/gradually$ cargo r --release 64 1 10000 100
better::SpinLock     avg 22.510158ms  min 13.162565ms  max 30.630918ms 
futex::Mutex         avg 86.1399ms    min 83.257265ms  max 90.748291ms 
std::sync::Mutex     avg 98.182966ms  min 93.767734ms  max 100.928829ms
bad::SpinLock        avg 590.23142ms  min 370.776725ms max 841.615878ms
ticket::TicketLock   avg 17.118030001s min 13.638864087s max 43.65164906s

