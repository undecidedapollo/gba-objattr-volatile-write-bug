cargo asm --target thumbv4t-none-eabi --profile release 0 > voladdress-release.txt
cargo asm --target thumbv4t-none-eabi --profile release-works 0 > voladdress-release-works.txt

cargo asm --target thumbv4t-none-eabi --profile release "write_obj_attr_volatile_each_halfword" > each-release.txt
cargo asm --target thumbv4t-none-eabi --profile release-works "write_obj_attr_volatile_each_halfword" > each-release-works.txt