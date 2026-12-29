# discloner
Toy program to clone some disks

## Platforms
- Linux

## Should I use it?
Probably not. This software is not tested in real world scenarios an is not stable.

But this status may change in the future, so stay tuned for stable releases.

## Build
Build it with the following command:
```
cargo build
```

Or, you can build and run it with Cargo using the following command: 
```
cargo run -- [OPTIONS] --input-file <INPUT FILE PATH>
```

This example clones the `input.img` image file into `out.img`.
```
cargo run -- -i input.img -o out.img
```

## Usage
```
Usage: discloner [OPTIONS] --input-file <INPUT FILE PATH>

Options:
  -i, --input-file <INPUT FILE PATH>
          The input file path.
  -o, --output-file <OUTPUT FILE PATH>
          The output file path. [default: ./out.img]
  -p, --progress-file <PROGRESS FILE PATH>
          The path of the file that discloner should use to store the cloning progress. [default: ./progress.json]
  -b, --block-size <SIZE>
          The amount of bits (N) that discloner will copy at a time.
          The suffix tells the program how much memory it needs to allocate
          and may have the following values:
          K = (N * 1024), KB = K, KiB = K,
          M = (N * 1024 * 1024), MB = M, MiB = M,
          G = (N * 1024 * 1024 * 1024), GB = G, GiB = G. [default: 4096]
  -c, --count <COUNT>
          The amount of blocks to be cloned. [default: 0]
  -s, --skip <SKIP>
          The amount of blocks to skip before start cloning. [default: 0]
  -a, --append
          Append the read bytes from [INPUT FILE] into the end of [OUTPUT FILE].
  -h, --help
          Print help
  -V, --version
          Print version
```

## Benchmark
For now, `discloner` can only copy the bytes from a file to another, but we can make some benchmarking already.

Here I clone a file with `1gb` of random bytes with both: `dd` and `discloner`.

`dd` sample (sorry, my systems screen language is pt_BR)
```
$ time dd if=./input.img of=./out.img

Output:

2097152+0 registro de entrada
2097152+0 registros de saída
1073741824 bytes (1,1 GB, 1,0 GiB) copiados, 6,60744 s, 163 MB/s
dd if=./input.img of=./out.img  0,28s user 6,27s system 99% cpu 6,609 total
```

`discloner` sample
```
time cargo run -- -i imgs/input.img -o imgs/out.img

Output:

cargo run -- -i imgs/input.img -o imgs/out.img  2,42s user 3,07s system 147% cpu 3,730 total
```

It's substantially faster, since `tokio` is doing some heavy lifting with the concurrency, but I will keep exploring the asynchronous reading and writing of files, to see how far I can get with the performance.
