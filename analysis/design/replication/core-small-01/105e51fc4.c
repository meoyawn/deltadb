// Generated c pseudocode; not original source.
// Address: 0x105e51fc4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtCs3D23YHuNlAj_7deltadb19history_replication53encode_history_replication_timeline_update_with_arity(long *a0,void *a1,unsigned int a2) // return-dupe
{
  unsigned long v1; // x22 | x23 | x25 | x8
  long v2; // stack - 0x60 | x0
  unsigned int *v3; // d0 | stack - 0x78 | x1 | x8 | x9
  unsigned int v4; // stack - 0x7c | w1 | w21
  long v5; // x0
  long v6; // x22 | x23 | x24 | x8
  long v7; // x23
  long *v8; // x22 | x24
  unsigned long v9; // x22 | x25
  void *v10; // q0 | stack - 0x70 | x8
  unsigned int *v11; // stack - 0x68 | x1 | x8
  unsigned long v12; // stack - 0x58
  
  v4 = a2;
  if (2 < a2 - 3) {
    v3 = &v4;
    v10 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
    v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943719c,&v3);
    *a0 = -1;
    a0[1] = v5;
    return;
  }
  v3 = NULL;
  v10 = (void *)0x1;
  v11 = NULL;
  __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,&v3);
  if (v2 == 2) {
    v5 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(a1,&v3);
    if (v5) goto label_105e52030;
    v8 = *(long **)(long *)((long)a1 + 0xd8);
    v9 = ((unsigned long *)a1)[0x1f];
    v1 = ((unsigned long *)a1)[0x1c];
    if (v9 <= 1)
      v1 = v9;
    __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,&v3,v1);
    if (v2 == 2) {
      if (v9 <= 1)
        v8 = (long *)((long)a1 + 0xd8);
      if (v1) {
        v6 = v1 << 5;
        do {
          v5 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(v8,&v3);
          if (v5) goto label_105e52030;
          v8 = &((long *)v8)[4];
          v6 -= 0x20;
        } while (v6);
      }
      v9 = ((unsigned long *)a1)[0x24];
      v6 = ((long *)a1)[0x20];
      v1 = ((unsigned long *)a1)[0x21];
      if (v9 <= 1)
        v1 = v9;
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,&v3,v1);
      if (v2 == 2) {
        if (v9 <= 1)
          v6 = (long)a1 + 0x100;
        if (v1) {
          v7 = v1 << 5;
          do {
            v5 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(v6,&v3);
            if (v5) goto label_105e52030;
            v6 += 0x20;
            v7 -= 0x20;
          } while (v7);
        }
        if (4 <= a2) {
          if (((char *)a1)[0x28] != '\x02') { // branch-flip
            if (v3 == v11)
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v3,v11,1,1,1);
            *(char *)((long)v10 + (long)v11) = 0x91;
            v11 = (unsigned int *)((long)v11 + 1);
            v5 = __RINvXs1V_NtCs3D23YHuNlAj_7deltadb7historyNtB7_21HistoryTimelineUpdateNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_((long)a1 + 0x20,&v3);
            if (v5) goto label_105e52030;
          }
          else {
            if (v3 == v11)
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v3,v11,1,1,1);
            *(char *)((long)v10 + (long)v11) = 0x90;
            v11 = (unsigned int *)((long)v11 + 1);
          }
          if ((a2 != 4) && (v5 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history20TimelineForkMetadataENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB1a_((long)a1 + 0x68,&v3), v5)) goto label_105e52030;
        }
        *a0 = (long)v3;
        a0[1] = (long)v10;
        a0[2] = (long)v11;
        return;
      }
    }
  }
  v5 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v12);
label_105e52030:
  *a0 = -1;
  a0[1] = v5;
  if (!v3)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v3,1);
  return;
}
