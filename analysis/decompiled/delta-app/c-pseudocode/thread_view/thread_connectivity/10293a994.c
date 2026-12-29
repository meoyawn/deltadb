// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::thread_connectivity::history_label
// Address: 0x10293a994; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8IpwkmZUuEM_11thread_view19thread_connectivity13history_label(unsigned long *a0,struct_72 *a1,struct_72 *a2,struct_119 *a3)
{
  long v1; // x17
  unsigned long v2; // x9
  long v3; // x13
  unsigned long v4; // x10
  unsigned long v5; // x12
  unsigned long v6; // tmp
  unsigned long v7; // x16
  unsigned int *v8; // x0
  long v9; // x11
  unsigned char v10; // b0 | d0 | h0 | s0 | w14
  unsigned long v11; // x15
  unsigned long v12; // d2
  
  v2 = a1->field_0x0;
  v4 = a1->field_0x8;
  if (v4 == a2->field_0x8 && v2 == a2->field_0x0) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1);
    if (v8) {
      *(unsigned short *)&v8[1] = 0x6461;
      *v8 = 0x65726854;
      *a0 = 6;
      a0[1] = (unsigned long)v8;
      a0[2] = 6;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if (a3->field_0x18) {
    v9 = 0;
    v11 = (v4 ^ ((unsigned long)(v2 * 0x517cc1b727220a95) >> 0x3b | v2 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v3 = a3->field_0x0;
    v5 = a3->field_0x8;
    v10 = v11 >> 0x39;
    v11 &= v5;
    v12 = *(unsigned long *)(v3 + v11);
    v7 = CONCAT17(-((unsigned char)((unsigned long)v12 >> 0x38) == v10),CONCAT16(-((unsigned char)((unsigned long)v12 >> 0x30) == v10),CONCAT15(-((unsigned char)((unsigned long)v12 >> 0x28) == v10),CONCAT14(-((unsigned char)((unsigned long)v12 >> 0x20) == v10),CONCAT13(-((unsigned char)((unsigned long)v12 >> 0x18) == v10),CONCAT12(-((unsigned char)((unsigned long)v12 >> 0x10) == v10),CONCAT11(-((unsigned char)((unsigned long)v12 >> 8) == v10),-((unsigned char)v12 == v10))))))));
    while( true ) {
      for (v7 = v7 & 0x8080808080808080; v7; v7 = v7 - 1 & v7) {
        v6 = (v7 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v7 >> 7 & 0xff00ff00ff00ff) << 8;
        v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
        v1 = v3 + (v11 + ((unsigned long)LZCOUNT(v6 >> 0x20 | v6 << 0x20) >> 3) & v5) * -0x28;
        if (v4 == *(unsigned long *)(v1 + -0x20) && v2 == *(long *)(v1 + -0x28)) {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1 + -0x18); // tail-call
          return;
        }
      }
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v12 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v12 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v12 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v12 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v12 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v12 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v12 >> 8) == '\xff'),-((char)v12 == '\xff')))))))),1) & 1) break;
      v9 += 8;
      v11 = v11 + v9 & v5;
      v12 = *(unsigned long *)(v3 + v11);
      v7 = CONCAT17(-((unsigned char)((unsigned long)v12 >> 0x38) == v10),CONCAT16(-((unsigned char)((unsigned long)v12 >> 0x30) == v10),CONCAT15(-((unsigned char)((unsigned long)v12 >> 0x28) == v10),CONCAT14(-((unsigned char)((unsigned long)v12 >> 0x20) == v10),CONCAT13(-((unsigned char)((unsigned long)v12 >> 0x18) == v10),CONCAT12(-((unsigned char)((unsigned long)v12 >> 0x10) == v10),CONCAT11(-((unsigned char)((unsigned long)v12 >> 8) == v10),-((unsigned char)v12 == v10))))))));
    }
  }
  __RNvMs7_NtCs3D23YHuNlAj_7deltadb7historyNtB5_9HistoryId5short(a0); // tail-call
  return;
}
