ASCII art generator

# How to build

clone repository and build:
```
$ git clone https://github.com/mesastraw/ascii_art_gen.git
cd ascii_art_gen
cargo build --release --locked
```

Then add binary to path:
```
mv target/release/ascii_art_gen /usr/local/bin
```

# Usage

```
./ascii_art_gen [OPTIONS] <FILE>
```

## Options

-g, --green-text This option sets the outputted ascii art colour to green

-i, --invert Invert the ascii image

-b, --bright-options  choose a method to calculate the brightness
