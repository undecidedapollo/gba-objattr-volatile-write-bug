#![no_std]

use gba::prelude::*;
use gba::video::obj::ObjAttr;

#[unsafe(no_mangle)]
pub fn write_obj_attr_volatile(obj: ObjAttr) {
    // This compiles to the same thing as
    // unsafe { core::ptr::write_volatile(OBJ_ATTR_ALL.index(0).as_mut_ptr(), obj);}
    OBJ_ATTR_ALL.index(0).write(obj);
}

#[unsafe(no_mangle)]
pub fn write_obj_attr_volatile_each_halfword(obj: ObjAttr) {
    unsafe {
        let ptr = OBJ_ATTR_ALL.index(0).as_mut_ptr();
        core::ptr::write_volatile(ptr.add(0) as *mut ObjAttr0, obj.0);
        core::ptr::write_volatile(ptr.add(1) as *mut ObjAttr1, obj.1);
        core::ptr::write_volatile(ptr.add(2) as *mut ObjAttr2, obj.2);
    }
}
