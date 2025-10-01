cargo asm --target thumbv4t-none-eabi --profile release "write_obj_attr_volatile" > release.txt
cargo asm --target thumbv4t-none-eabi --profile release-works "write_obj_attr_volatile" > release-works.txt
