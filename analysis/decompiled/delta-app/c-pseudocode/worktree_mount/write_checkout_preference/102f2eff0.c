// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::write_checkout_preference
// Address: 0x102f2eff0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCs22YO9kUvf1T_14worktree_mount25write_checkout_preference(unsigned long a0,void *a1,struct_16 *a2,unsigned int a3)
{
  unsigned long v1; // d0 | ram 0x106fe7200 | stack - 0x70
  long *v2 [2]; // stack - 0x40 | x8
  unsigned long *v3; // x0 | x21
  long v4; // x9
  unsigned long v5; // q0 | x1 | x19
  unsigned __int128 v6; // x1:x0
  unsigned long v7; // q0 | ram 0x106fe7208 | stack - 0x68
  unsigned long *v8; // stack - 0x60 | x0 | x21
  char v9 [16]; // q0 | ram 0x10776b700 | stack - 0x58 | x8
  unsigned long v10; // stack - 0x48 | x1 | x21 | x3 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
  if (v3) {
    v5 = a2->field_0x8;
    *v3 = a2->field_0x0;
    v3[1] = v5;
    v1 = dat_106fe7200;
    v7 = dat_106fe7208;
    v8 = v3;
    memcpy(&v9,&dat_10776b700,0x10);
    v10 = a3;
    v6 = (*((void **)a1)[8])(a0,"INSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",0x81,&v1,2);
    v5 = SUB168(v6,8);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,0x10,1);
    if (3 <= (unsigned long)*(unsigned long *)&v9[8]) {
      if ((*(unsigned long *)&v9[8] != 3) && (v10 == 0xffffffffffffffff)) {
        v4 = *v2[0];
        *v2[0] = v4 + -1;
        if (!(v4 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v2);
      }
      else if (v10)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[0],v10,1);
    }
    if (!(SUB168(v6,0) & 1))
      v5 = 0;
    return v5;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
