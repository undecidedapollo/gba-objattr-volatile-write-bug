#![no_std]

use gba::prelude::*;
use gba::video::obj::ObjAttr;

#[unsafe(no_mangle)]
pub fn write_obj_attr_volatile(obj: ObjAttr) {
    OBJ_ATTR_ALL.index(0).write(obj);
}
