// Generated c pseudocode; not original source.
// Address: 0x105c5c298; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(void *a0,char (*a1)[16])
{
  char v1 [16]; // stack - 0x90
  char (*v2)[16]; // stack - 0x60 | x11
  void *v3; // pc
  unsigned long v4; // stack - 0x368 | x9
  char v5 [8]; // q0 | stack - 0x90 | x8 | x9
  long *v6; // stack - 0x88 | x23 | x8
  char v7 [16]; // stack - 0xc8
  unsigned long v8 [2]; // stack - 0x350 | w21 | w8
  long v9; // tmp_ldxn | x8 | x9
  long v10; // stack - 0x90 | tmp_ldxn | x10 | x12 | x22 | x8
  long *v11; // stack - 0x360 | x10 | x8
  unsigned long v12; // stack - 0x80 | x8
  unsigned long v13; // x9
  long v14; // x10
  char (*v15)[16]; // stack - 0x60 | x11
  unsigned long v16; // stack - 0x80 | x10 | x11 | x12 | x19 | x21
  long *v17; // stack - 0x88 | x19 | x20 | x21 | x9
  unsigned int *v18; // x20
  long *v19; // stack - 0x88 | x23
  long *v20; // stack - 0x360 | x10 | x8
  void *v21; // stack - 0x358 | x0 | x10
  char v22; // stack - 0xb8 | w8
  char v23; // stack - 0x80 | w12
  undefined7 v24; // stack - 0x7f
  char v25; // stack - 0x78
  undefined7 v26; // stack - 0x77
  char v27; // stack - 0x70
  char v28 [15]; // stack - 0x6f
  char (*v29)[16]; // stack - 0x60 | x11
  
  v11 = ((long **)a0)[4];
  if (*(long *)((long)a0 + 8)) { // branch-flip
    if (v11) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt((char *)0x1091c1f18,0x5b,0x10992fd68);
      v3 = (void *)SoftwareBreakpoint(1,0x105c5c5f0); // jump-as-call, return-dupe
      return (long *)(*v3)();
    }
    v4 = 0;
    v11 = (long *)((long)a0 + 8);
  }
  else {
    v4 = 1;
    if (!v11)
      v4 = 2;
  }
  *(unsigned int *)&v8[0] = 0;
  v21 = a0;
  v10 = *(long *)*a1;
  v17 = *(long **)&(*a1)[8];
  v1 = *a1;
  v9 = *v17;
  *v17 = v9 + 1;
  v20 = v11;
  if (v9 < 0) {
    v3 = (void *)SoftwareBreakpoint(1,0x105c5c5f0);
    return (long *)(*v3)();
  }
  v16 = *(unsigned long *)a1[1];
  memcpy(&v5,&v1,0x10);
  v24 = (undefined7)(v16 >> 8);
  v23 = v16;
  *(unsigned int *)&v8[0] = 0;
  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB19_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB19_9file_tree9EntryPathENtNtB8_9allocator12ArcAllocatorE12seek_forwardB2o_EB19_(&v4,v5,0);
  if (*(unsigned long *)v5 != 0xffffffffffffffff) {
    v9 = *v6;
    *v6 = v9 + -1;
    LORelease();
    if (v9 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v6);
    }
  }
  if (!(unsigned int)v8[0])
    return (long *)0;
  v11 = *(long **)((long)v8 + ((unsigned long)(unsigned int)v8[0] * 5 + -1) * 2 * 4);
  if ((*v11 == 1) && (v13 = *(unsigned long *)((long)v8 + (unsigned long)(unsigned int)v8[0] * 10 * 4), v13 < *(unsigned int *)&v11[99])) {
    v14 = v11[v13 * 0xf + 100];
    v19 = (long *)v11[v13 * 0xf + 0x65];
    v9 = *v19;
    *v19 = v9 + 1;
    if (v14 != 2) { // branch-flip
      if (v14 != 1) { // branch-flip
        if (v9 < 0) {
          v3 = (void *)SoftwareBreakpoint(1,0x105c5c5f0);
          return (long *)(*v3)();
        }
        *(long *)v5 = 1;
      }
      else {
        if (v9 < 0) {
          v3 = (void *)SoftwareBreakpoint(1,0x105c5c5f0);
          return (long *)(*v3)();
        }
        *(long *)v5 = 0;
      }
    }
    else {
      if (v9 < 0) {
        v3 = (void *)SoftwareBreakpoint(1,0x105c5c5f0);
        return (long *)(*v3)();
      }
      *(long *)v5 = 2;
    }
    v12 = v11[v13 * 0xf + 0x66];
    v24 = (undefined7)(v12 >> 8);
    v23 = v12;
    v6 = v19;
    if (*(long *)v5 == (char[8])v10) {
      if (v19 != v17 && v12 == v16) { // branch-flip
        if (!memcmp(&v19[2],&v17[2],v16)) {
label_105c5c470:
          v10 = *v19;
          *v19 = v10 + -1;
          LORelease();
          if (v10 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v6);
          }
          v16 = v11[v13 * 0xf + 0x69];
          v17 = (long *)v11[v13 * 0xf + 0x68];
          if ((unsigned long)v11[v13 * 0xf + 0x67] <= 1) {
            v16 = v11[v13 * 0xf + 0x67];
            v17 = &v11[v13 * 0xf + 0x68];
          }
          v10 = v16 * 0x58;
          v2 = (char (*)[16])&v17[-0xb];
          do {
            v15 = v2;
            if (!v10) goto label_105c5c554;
            v2 = (char (*)[16])&v15[5][8];
            v10 -= 0x58;
          } while (v15[10][8] != '\x01');
          if (v15[6][8] != '\x02') {
            v28._0_15_ = SUB1615(*(char (*)[16])&v15[7][8],1);
            v25 = (char)((unsigned long)*(unsigned long *)&v15[6][9] >> 0x38);
            v24 = (undefined7)*(unsigned long *)&v15[6][9];
            v27 = (char)((unsigned long)*(unsigned long *)&v15[7][1] >> 0x38);
            v26 = (undefined7)*(unsigned long *)&v15[7][1];
            *(unsigned __int128 *)v5 = *v2;
            v23 = v15[6][8];
            v29 = v2;
            __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(v7,&v15[0xb],&v17[v16 * 0xb],v5);
            v17 = NULL;
            if (v22 != '\x02')
              v17 = &v11[v13 * 0xf + 100];
            goto label_105c5c558;
          }
          goto label_105c5c554;
        }
      }
      else if (!(v19 != v17 || v12 != v16)) goto label_105c5c470;
    }
    v10 = *v19;
    *v19 = v10 + -1;
    LORelease();
    if (v10 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v6);
    }
  }
label_105c5c554:
  v17 = NULL;
label_105c5c558:
  v16 = (unsigned long)(unsigned int)v8[0];
  if ((unsigned int)v8[0]) {
    *(unsigned int *)&v8[0] = 0;
    v18 = &((unsigned int *)v8)[4];
    do {
      if (*(long *)&v18[0xfffffffffffffffe] != -1) {
        v10 = **(long **)v18;
        **(long **)v18 = v10 + -1;
        LORelease();
        if (v10 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v18);
        }
      }
      v18 = &v18[10];
      v16 -= 1;
    } while (v16);
  }
  return v17;
}
