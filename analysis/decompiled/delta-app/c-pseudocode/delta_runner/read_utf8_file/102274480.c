// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::read_utf8_file::ReadUtf8FileError>::user_message
// Address: 0x102274480; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs9gzNNEMJy83_12delta_runner14read_utf8_fileNtB2_17ReadUtf8FileError12user_message(unsigned long a0,void *a1) // return-dupe x6
{
  long v1; // stack - 0x68 | x1
  long *v2; // stack - 0x50 | x8
  unsigned int v3; // w0 | w8
  unsigned long v4; // x8
  void *v5; // pc | x8
  unsigned long v6; // x9
  unsigned long v7; // stack - 0x60
  void *v8; // stack - 0x48
  unsigned long *v9; // stack - 0x40 | x20
  void *v10; // stack - 0x38
  
  __RNvNtCs9gzNNEMJy83_12delta_runner14read_utf8_file16user_facing_path(&v1,((unsigned long *)a1)[1],((unsigned long *)a1)[2]);
  v4 = *(unsigned long *)((long)a1 + 0x18);
  v6 = v4 & 3;
  if (2 <= v6) { // branch-flip
    if (v6 != 2) {
      v3 = (unsigned int)(v4 >> 0x20) & 0xff;
      goto label_102274564;
    }
    v5 = *(void **)(__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8);
    v3 = (*v5)(v4 >> 0x20) & 0xff;
    if (0xe <= v3) goto label_102274510;
label_102274568:
    if (!v3) {
      v2 = &v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938fe83,&v2);
      if (!v1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1); // return-dupe
      return;
    }
    if (v3 == 1) {
      v2 = &v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938feb7,&v2);
      if (!v1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
      return;
    }
  }
  else {
    if (v6) { // branch-flip
      v3 = *(unsigned char *)(v4 + 0x1f);
label_102274564:
      if (v3 <= 0xd) goto label_102274568;
    }
    else {
      v3 = *(unsigned char *)(v4 + 0x10);
      if (*(unsigned char *)(v4 + 0x10) <= 0xd) goto label_102274568;
    }
label_102274510:
    if (v3 == 0xe) {
      v2 = &v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938fefa,&v2);
      if (!v1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
      return;
    }
    if (v3 == 0xf) {
      v2 = &v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938ff3a,&v2);
      if (!v1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
      return;
    }
    if (v3 == 0x15) {
      v2 = &v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938ff90,&v2);
      if (!v1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
      return;
    }
  }
  v2 = &v1;
  v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v10 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
  v9 = (unsigned long *)((long)a1 + 0x18);
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938ffc7,&v2);
  if (!v1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
  return;
}
