// Generated c pseudocode; not original source.
// Address: 0x105d7726c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch13causal_parent(unsigned long *a0,void *a1)
{
  unsigned long *v1; // x0 | x23 | x8 | x9
  unsigned long *v2; // x23
  char *v3; // d0 | stack - 0x80 | x0 | x22 | x9
  unsigned long v4; // stack - 0x60 | x10 | x25 | x8 | x9
  unsigned long v5; // q0 | stack - 0x78 | x10
  char v6; // stack - 0x51
  char *v7; // x0 | x22
  char **v8; // sp | x0
  unsigned long v9; // stack - 0x60 | stack - 0x78 | x1 | x10 | x25 | x8 | x9
  long v10; // x8
  unsigned long v11; // x20
  unsigned long *v12; // x23
  unsigned long *v13; // x22 | x24
  unsigned __int128 v14; // x1:x0
  unsigned long v15; // d1 | stack - 0x70
  unsigned long v16; // q1 | stack - 0x68
  
  v13 = &v5;
  v10 = ((long *)a1)[2] * 0x110;
  v2 = (unsigned long *)(((long *)a1)[1] + -0xc0);
  do {
    v12 = v2;
    if (!v10) {
      *a0 = 0;
      a0[1] = (long)a1 + 0x38;
      return;
    }
    v2 = &v12[0x22];
    v10 -= 0x110;
  } while ((long)v12[0x18] < 0);
  v9 = ((unsigned long *)a1)[8];
  v1 = *(void **)(unsigned long *)((long)a1 + 0x38);
  if (((unsigned long *)a1)[0xb] <= 1) {
    v9 = ((unsigned long *)a1)[0xb];
    v1 = (unsigned long *)((long)a1 + 0x38);
  }
  v11 = v9 << 5;
  if (2 <= v9) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,8);
    if (v7) {
      memcpy(v7,v1,v11);
      v3 = v7;
      v4 = v9;
      goto label_105d77330;
    }
    v14 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v11);
    v9 = SUB168(v14,8);
    v8 = SUB168(v14,0);
  }
  else {
    memcpy(&v3,v1,v11);
    v13 = &v4;
label_105d77330:
    *v13 = v9;
    v9 = v12[0x23];
    v1 = (unsigned long *)*v2;
    if ((unsigned long)v12[0x26] <= 1) {
      v9 = v12[0x26];
      v1 = v2;
    }
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1G_8adapters6copied6CopiedINtNtNtB1I_5slice4iter4IterBJ_EEEBN_(&v3,v1,&v1[v9 * 4]);
    v9 = v5;
    v8 = (char **)v3;
    if (v4 <= 1) {
      v9 = v4;
      v8 = &v3;
    }
    if (v9 <= 1) goto label_105d77374;
    if (v9 <= 0x14) {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(v8,v9,1,&v6);
      goto label_105d77374;
    }
  }
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNvYBT_NtNtB8_3cmp10PartialOrd2ltEBX_(v8,v9,&v6);
label_105d77374:
  __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E8dedup_byNCNvB2_5dedup0EBN_(&v3);
  a0[1] = (unsigned long)v3;
  a0[2] = v5;
  a0[3] = v15;
  a0[4] = v16;
  a0[5] = v4;
  *a0 = 1;
  return;
}
