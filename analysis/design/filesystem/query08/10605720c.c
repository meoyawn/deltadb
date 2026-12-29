// Generated c pseudocode; not original source.
// Address: 0x10605720c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs6_NtCs3D23YHuNlAj_7deltadb9file_treeNtB5_12FileContents16from_clean_bytes(char *a0,long *a1,unsigned long a2) // return-dupe x3
{
  long v1; // stack - 0x68 | x22 | x8
  long *v2; // stack - 0x78 | x0 | x20
  long v3; // tmp_ldxn | x1 | x25 | x8
  unsigned long *v4; // x0 | x24 | x26
  unsigned long *v5; // x0 | x24 | x26
  unsigned __int128 v6; // x1:x0
  unsigned long v7; // stack - 0x70 | x1 | x21
  void *v8; // stack - 0x60 | x1 | x23
  unsigned long v9; // stack - 0x58 | x2 | x21
  
  v2 = a1;
  v7 = a2;
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v1,&a1[2]);
  if (v1 != 1) {
    __RNvNtCs3D23YHuNlAj_7deltadb9file_tree21classify_line_endings(&v1,v8,v9);
    if (v1 == -1) {
      *(long **)&a0[8] = a1;
      *(unsigned long *)&a0[0x10] = a2;
      *a0 = 0;
      return;
    }
    if (v1 != -2) {
      v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v9);
      v3 = SUB168(v6,8);
      v5 = SUB168(v6,0);
      v4 = v5;
      if (v3) {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v3,v5);
      }
      if (v4) {
        *v4 = 1;
        v4[1] = 1;
        memcpy(&v4[2],v8,v9);
        if (v1)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v1,1);
        *(unsigned long **)&a0[8] = v4;
        *(unsigned long *)&a0[0x10] = v9;
        *a0 = 3;
        v3 = *a1;
        *a1 = v3 + -1;
        LORelease();
        if (v3 != 1)
          return;
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v2);
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v5,v3);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
  if (v4) {
    *v4 = 1;
    v4[1] = (unsigned long)a1;
    v4[2] = a2;
    *(unsigned long *)&a0[8] = 0x109942a88;
    *(long **)&a0[0x10] = &a1[2];
    *(unsigned long *)&a0[0x18] = a2;
    *(unsigned long **)&a0[0x20] = v4;
    *a0 = 1;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
}
