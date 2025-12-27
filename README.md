[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/VT9bB7CI)

# Author
**Name:** Julián Álvarez  
**Student ID:** 110825  

# ✈️ Concurrent Flight Analysis in Rust (Fork-Join Model)

## Introduction

The goal of this project is to implement a **Rust** application that processes flight information using the **Fork-Join** model.  
The program analyzes large-scale U.S. flight datasets to extract yearly metrics, applying concurrent transformations over large volumes of data (minimum 4 GB).

The system allows parametrization of:
- The number of threads used.
- The range of years to process.
- The directory containing the CSV files.

---

## Dataset Used

**Name:** Air Flight Dataset  
**Source:** [Kaggle – Flight Delay Dataset 2018–2022](https://www.kaggle.com/datasets/robikscube/flight-delay-dataset-20182022)

The dataset contains complete information about U.S. flights since January 2018, including airline and airport details.  
It is designed to support predictive and comparative analyses, such as:
- Identifying flights likely to be canceled or delayed.
- Estimating delay magnitude.
- Comparing airlines and airports by punctuality and efficiency.

For this project, files of the form `Combined_Flights_XXXX.csv` were used, where `XXXX` denotes the year (e.g., `2018`, `2019`).  
Each file consolidates all months of the year, and each record represents a single flight with its most relevant data.

### Key extracted fields
- Flight date and month  
- Operating airline (*Marketing Airline*)  
- Origin and destination airports  
- Departure and arrival delays  
- Flight cancellation status  

> **Note:** Two types of delays are considered:
> - **Departure Delay:** difference between scheduled and actual departure time  
> - **Arrival Delay:** difference between scheduled and actual arrival time  

---

## CSV File Reading and Parallelism

The CSV files are **line-based**, meaning each record occupies exactly one line of text.  
Attempting to read a single file concurrently by splitting it into **byte ranges** introduces several issues:
- Ensuring each thread starts and ends exactly at line boundaries (`\n`)
- Handling the header only once
- Coordinating file descriptors and seek operations

Managing **offsets and line boundaries** adds complexity, increases error risk, and reduces code clarity.

---

### Adopted Strategy

Since the dataset is already split into yearly files, the chosen approach is to process files in parallel, assigning each file to an independent thread.  
Each thread performs a **sequential read** of its CSV file, while **processing data in parallel by chunks** (blocks of lines) using the [`rayon`](https://crates.io/crates/rayon) library.

This approach provides:
- **Efficient sequential I/O:**  
  Minimizes syscalls and leverages OS prefetching and disk locality.
- **Explicit memory control:**  
  Chunk size defines maximum RAM usage, suitable for large datasets (≥ 4 GB).
- **Fewer edge cases and safer code:**  
  No need to reconstruct split lines or coordinate seeks across threads.
- **Parallelism where it matters:**  
  Parsing and aggregation (CPU-bound work) are executed in parallel via Rayon.

Partial results computed per chunk are merged to generate complete yearly metrics.  
The main thread then collects yearly results and prints them in chronological order, showing the top 3 results per year for each transformation, enabling easy comparison of trends across periods.

---

## Applied Transformations: Detailed Analysis

The flight dataset analysis focuses on three main dimensions: **airline delays**, **airport reliability**, and **airport connectivity**.

---

### Top 3 Airlines by Average Monthly Delay

**Objective:**  
Identify airlines with the highest average monthly arrival delays, considering only operated and non-canceled flights.

**Methodology:**
1. Compute the **average arrival delay** per airline and month.
2. Compute the **standard deviation** of delays to assess consistency.
3. Filter to obtain the **monthly Top 3 airlines** with the highest delays.

**Interpretation:**
- The **mean delay** compares overall airline efficiency.
- The **standard deviation** reflects performance consistency; high deviation indicates unpredictability.
- This analysis is useful for **passengers, airports, and regulators** to detect systematic delay patterns.

---

### Top 3 Airports by Reliability

**Objective:**  
Evaluate airport reliability by combining **departure delays** and **cancellations**, identifying the most efficient and consistent airports.

**Methodology:**
1. **Average departure delay:**  
   Sum all departure delays for outbound flights at each airport and divide by the number of considered flights.  
   - Negative delays indicate early departures.
   - A negative average means flights tend to depart earlier than scheduled.

2. **Cancellation rate:**  
   Percentage of canceled flights over total scheduled flights per airport.

3. **Reliability score calculation:**  
   A weighted combination, for example:  
   `score = 0.7 × avg_delay + 0.3 × (cancel_rate × 100)`  
   - Average delay can be negative, while cancellations are always positive.
   - An airport with early departures and no cancellations may achieve a negative score.

**Interpretation:**  
This metric allows **airport comparison and hub detection** based on operational efficiency.

---

### Top 3 Airports by Connectivity

**Objective:**  
Determine airports with the largest number of unique destinations, identifying strategic hubs in the air network.

**Methodology:**
1. Build a set of **distinct reachable destinations** per origin airport.
2. Count the total number of destinations.
3. Select the **Top 3 most connected airports**.

**Interpretation:**  
High connectivity indicates a central role in **air logistics**, enabling transfers and route flexibility.  
This metric is critical for **route planning, operational optimization, and airline expansion strategies**.

---

### Overall Relevance of Transformations

- **Average delays and standard deviation:** Airline efficiency and consistency.
- **Reliability score:** Integrated evaluation of airport performance.
- **Connectivity:** Identification of strategic hubs and network complexity.

---

## Execution Command

The program is compiled and executed using Cargo in **release mode** for optimal performance:

```bash
cargo run --release -- <threads> <from_year> <to_year> [dir]
```

## Parameters

| Parameter        | Description |
|------------------|-------------|
| `threads`        | Number of threads used for concurrent processing |
| `from_year`      | Start year (e.g., 2018) |
| `to_year`        | End year (inclusive) |
| `dir` (optional) | Directory containing combined CSV files (default: `data`) |

### Example

```bash
cargo run --release -- 4 2018 2019 data/
```

## Threading Considerations

The program uses **Rayon** to implement the **Fork-Join** model, where each yearly file is processed independently in separate threads.

- Data is divided into **chunks**, and transformations are applied concurrently.
- A specific year range (`from_year → to_year`) can be processed selectively.

---

## Performance Analysis

### Measurement Methodology

Performance was evaluated by varying the number of threads using:

```bash
/usr/bin/time -v cargo run --release -- <N_THREADS> 2018 2021 data/
```
The measurements include:
- Real execution time  
- CPU usage  
- Memory consumption  
- File I/O  
- Page faults  
- Context switches  

Experiments were conducted with **1, 2, and 4 threads**, processing full datasets from **2018 to 2021**.

---

## Average Execution Results

Tests were run on a personal computer with:
- **CPU:** 4-core Intel processor  
- **Storage:** SSD  
- **OS:** Ubuntu on WSL2 (Windows)

| Threads | Real Time (s) | User Time (s) | System Time (s) | Max Memory (MB) |
|--------:|---------------:|--------------:|----------------:|----------------:|
| 1       | 29.67          | 23.19         | 5.42            | 40.2            |
| 2       | 18.26          | 28.56         | 4.53            | 73.4            |
| 4       | 12.39          | 36.09         | 5.40            | 128.1           |

Values correspond to the **average of 5 independent runs**.

---

## Metric Interpretation

- **Real Time:** Decreases significantly with more threads (29.67 s → 12.39 s), showing effective parallelism, though not linear due to synchronization overhead and disk I/O bottlenecks.
- **User Time:** Increases with thread count, indicating higher total CPU utilization.
- **System Time:** Remains relatively stable (~5 s), suggesting OS overhead does not scale significantly.
- **Memory:** Grows with thread count, as each thread maintains its own data structures.

---

## Performance Charts

### Real Time vs Number of Threads

A clear reduction in real execution time is observed as the number of threads increases.  
With **4 threads**, the real time is reduced by **58%** compared to execution with 1 thread.  
This chart clearly illustrates the scalability of the program.

![Real Time vs Threads](Imagenes/TiempoHilos.png)

To evaluate the effect of parallelism, two key metrics are used:

---

### Speedup

**Speedup** measures how much faster the program runs when using multiple threads compared to a single thread.

Speedup(N) = T_1 / T_N

where:
- \(T_1\) = real execution time with 1 thread  
- \(T_N\) = real execution time with N threads  

| Threads | Speedup |
|--------:|--------:|
| 1       | 1.00    |
| 2       | 1.61    |
| 4       | 2.37    |

![Speedup vs Threads](Imagenes/SpeedUp.png)

With **4 threads**:
- **Speedup(4) = 2.37**

This means the program runs approximately **2.4× faster** with 4 threads than with 1 thread.

---

### Efficiency

**Efficiency** measures how well the available threads are utilized, i.e., what fraction of the additional CPU resources actually contributes to speeding up the program.

 Efficiency(N) = Speedup(N)/N

| Threads | Efficiency |
|--------:|-----------:|
| 1       | 1.00       |
| 2       | 0.80       |
| 4       | 0.59       |

![Efficiency](Imagenes/eficiencia.png)

- With **1 thread**, efficiency is 100% by definition.
- With **2 threads**, efficiency drops to ~80%, indicating that work is effectively distributed, though some time is lost due to synchronization and disk I/O.
- With **4 threads**, efficiency falls to ~60%, showing that adding more threads no longer yields proportional gains. This reflects coordination overhead, disk contention, and CSV reading bottlenecks.

Overall scalability is good: with 4 threads, real execution time drops to nearly **one third** of the sequential time. However, efficiency decreases as threads are added, highlighting the **I/O-bound** nature of the program and synchronization costs.

---

## Memory Consumption by Number of Threads

This section shows how maximum memory usage varies as the number of threads increases.

| Threads | Max Memory (MB) |
|--------:|----------------:|
| 1       | 40.192          |
| 2       | 73.408          |
| 4       | 128.128         |

![Memory vs Threads](Imagenes/memoriaHilos.png)

Memory usage grows approximately **linearly** with the number of threads.  
This is expected: each thread loads its own partial dataset and maintains internal data structures.  
With 4 threads, the program uses ~128 MB, which is still reasonable considering the large CSV files being processed.

---

## Performance Analysis Conclusions

### Scalability

The results show that the program benefits from parallelism:
- With **2 threads**, real execution time drops from 29.6 s to 18.3 s (≈38% reduction).
- With **4 threads**, it decreases further to 12.4 s (≈58% reduction compared to 1 thread).
- This indicates that work is distributed across CPU cores, but the achieved speedup (1.6× with 2 threads and 2.4× with 4 threads) is limited by the **I/O-bound nature** of CSV processing.
- Efficiency decreases as more threads are added (100% → 80% → 59%), showing time lost to coordination, parsing, and I/O waits. Even so, reducing total execution time to less than half with 4 threads demonstrates good practical scalability.

### CPU and Memory Usage

- CPU usage increases almost linearly (95% → 181% → 378%), indicating that threads effectively utilize available cores.
- Memory usage grows approximately linearly with the number of threads: 40 MB → 73 MB → 128 MB, which is expected since each thread processes its own data chunk.
- The charts clearly visualize the relationship between thread count, execution time, and resource consumption.

### Identified Limitations

- Reading large CSV files limits parallel speedup; the program is **I/O-bound** rather than purely CPU-bound.
- Efficiency drops when moving from 2 to 4 threads, suggesting that disk or filesystem throughput becomes the dominant bottleneck.
- Synchronization and memory allocation overhead further prevent ideal speedup.

---

## Possible Improvements

1. **I/O-Bound Optimization**  
   - **Why:** The program is partially I/O-bound; *System Time* increases as the number of threads grows.  
   - **How:** Use binary formats that are faster to parse, such as **Parquet** or **Apache Arrow**, to reduce file reading and parsing time.

2. **Efficient and Adaptive Parallelism**  
   - **Why:** Parallel efficiency does not scale linearly due to synchronization overhead and I/O constraints.  
   - **How:** Dynamically adjust the number of threads based on CPU and I/O load. Overlap reading and processing using separate thread pools.  
     Implement a **producer–consumer pipeline**, where a reader thread produces chunks and worker threads process them in parallel, overlapping I/O and computation to reduce idle time.

3. **More Efficient Data Structures**  
   - **Why:** Each thread maintains its own `HashMap` and `HashSet`, causing memory usage to grow nearly linearly with thread count.  
   - **How:** Use more compact or specialized structures such as **`FxHashMap`** from `rustc_hash`, which is faster and lighter.  
     Represent destinations as **integer indices instead of strings**, reducing memory usage and improving cache locality.