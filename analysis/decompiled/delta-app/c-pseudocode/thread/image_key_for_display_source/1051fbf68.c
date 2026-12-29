// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::image_key_for_display_source
// Address: 0x1051fbf68; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvCsd3o7nXBhynO_6thread28image_key_for_display_source(struct_3 *a0,unsigned long a1)
{
  char v1 [16]; // x1 | x19
  unsigned long *v2; // x0 | x21 | x22
  char *v3; // stack - 0x78 | x9
  long v4; // stack - 0x68 | x1
  unsigned long v5; // stack - 0x50
  unsigned long *v6; // x0 | x22
  undefined8 v7; // x0
  long v8; // x1 | x21
  unsigned long v9; // x1 | x19
  unsigned __int128 v10; // x1:x0
  long v11; // stack - 0x70 | x8
  void *v12; // stack - 0x60 | x20
  unsigned long v13; // stack - 0x58 | x1 | x19
  void *v14; // stack - 0x48
  char **v15; // stack - 0x40 | x8
  void *v16; // stack - 0x38
  
  v11 = a1 - 0x13;
  if ((a1 <= 0x12) || ((a0->field_0x0 != 0x6d692d61746c6564 || a0->field_0x8 != 0x656372756f732d67) || *(long *)((long)&a0->field_0x8 + 3) != 0x2f2f3a656372756f)) {
    *(unsigned long *)&v1[8] = 0;
    *(unsigned long *)v1 = v9;
    return *(unsigned __int128 *)v1 << 0x40;
  }
  v3 = &((char *)&a0[1].field_0x0)[3];
  v5 = 0x1098ad210;
  v14 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
  v15 = &v3;
  v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x109406136,&v5);
  v10 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v13);
  v8 = SUB168(v10,8);
  v6 = SUB168(v10,0);
  v2 = v6;
  if (v8) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,v6);
  }
  if (v2) {
    *v2 = 1;
    v2[1] = 1;
    memcpy(&v2[2],v12,v13);
    if (v4)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4,1);
    v7 = (unsigned long)v2;
    return v7;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v6,v8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
