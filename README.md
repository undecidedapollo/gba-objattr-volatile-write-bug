# Issue writing ObjAttrAll

Writing to OBJ_ATTR_ALL doesn't always update OAM as expected. In dev mode or with optimization 2/3 the OAM update will work as expected.
In optimization mode "s" or "z" it will replace the individual half word writes with a memcpy which I believe is copying things byte by byte.

Generated assembly for write_obj_attr_volatile in `voladdress-release.txt` and `voladdress-release-works.txt`

Generated assembly for write_obj_attr_volatile_each_halfword in `each-release.txt` and `each-release-works.txt`