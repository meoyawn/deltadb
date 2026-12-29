// Generated c pseudocode; not original source.
// Address: 0x10628e18c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag15minimal_version(char (*a0)[16],unsigned long a1,unsigned long *a2) // return-dupe
{
  unsigned long *v1; // stack - 0x80 | x8
  unsigned long *v2; // x1 | x9
  unsigned long v3; // stack - 0xc8 | stack - 0xd8 | x10 | x22 | x8 | x9
  char v4 [16]; // q0 | stack - 0x70 | stack - 0xc0
  long v5; // stack - 0x90
  char v6 [16]; // q0 | stack - 0x50 | stack - 0x70 | stack - 0xc0 | x1 | x10 | x11 | x8
  char v7; // stack - 0x41
  long v8; // stack - 0x90 | stack - 0xd0 | x0
  char *v9; // x0 | x9
  unsigned long v10; // stack - 0x50 | stack - 0xb8 | stack - 0xc8 | stack - 0xd8 | x1 | x10 | x11 | x22 | x8 | x9
  long v11; // stack - 0x88 | x8
  unsigned long v12; // stack - 0xc8 | stack - 0xd8 | x10 | x22 | x8 | x9
  char v13 [16]; // q0 | q1 | stack - 0x70 | stack - 0xc0 | x1:x0
  long v14; // stack - 0x90 | stack - 0xd0 | x0
  unsigned long v15; // stack - 0xc8 | stack - 0xd8 | x10 | x22 | x8 | x9
  char v16 [16]; // q1 | stack - 0x60 | stack - 0xb0
  unsigned long v17; // stack - 0x50 | stack - 0xa0 | x8
  long v18; // stack - 0x88
  unsigned long *v19; // stack - 0x80
  unsigned long v20; // stack - 0x78
  char v21 [16]; // q1 | stack - 0x60
  unsigned long v22; // stack - 0x50 | x8
  
  v10 = a2[1];
  v2 = (unsigned long *)*a2;
  if ((unsigned long)a2[4] <= 1) {
    v10 = a2[4];
    v2 = a2;
  }
  if (v10) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10 << 5,8);
    if (v8) {
      v11 = 0;
      v12 = v10;
      do {
        v13 = ((char (*)[16])((long)v2 + v11))[1];
        *(char (*)[16])(v8 + v11) = *(char (*)[16])((long)v2 + v11);
        ((char (*)[16])(v8 + v11))[1] = v13;
        v11 += 0x20;
        v12 -= 1;
      } while (v12);
      goto label_10628e208;
    }
    v13 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v10 << 5);
    v10 = SUB168(v13,8);
    v9 = SUB168(v13,0);
  }
  else {
    v8 = 8;
label_10628e208:
    v11 = v8 + v10 * 0x20;
    v1 = &v3;
    v22 = 0;
    v3 = v10;
    v14 = v8;
    v15 = v10;
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1G_8adapters6filter6FilterINtNtB2I_6copied6CopiedINtNtNtB1I_5slice4iter4IterBJ_EENCNvMsj_NtBL_3dagNtB4c_10HistoryDag15minimal_version0EEBN_(v4,&v5);
    v17 = v22;
    memcpy(&v6,&v4,0x10);
    memcpy(&v13,&v6,0x10);
    memcpy(&v16,&v21,0x10);
    *(unsigned long *)v6 = SUB168(*(unsigned __int128 *)v4,0);
    *(unsigned long *)&v6[8] = SUB168(*(unsigned __int128 *)v4,8);
    v9 = (char *)*(unsigned long *)v6;
    if (v22 <= 1) {
      *(unsigned long *)&v6[8] = v22;
      v9 = v6;
    }
    if (*(unsigned long *)&v6[8] <= 1) goto label_10628e25c;
    v10 = *(unsigned long *)&v6[8];
    if (*(unsigned long *)&v6[8] <= 0x14) {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(v9,*(unsigned long *)&v6[8],1,&v7);
      goto label_10628e25c;
    }
  }
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNvYBZ_NtNtB8_3cmp10PartialOrd2ltINtNtCshxvaOLs88l5_5alloc3vec3VecBZ_EEB13_(v9,v10,&v7);
label_10628e25c:
  __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E8dedup_byNCNvB2_5dedup0EBN_(v6);
  *a0 = *(unsigned __int128 *)v6;
  a0[1] = *(unsigned __int128 *)v16;
  *(unsigned long *)a0[2] = v17;
  if (!v3)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v3 << 5,8);
  return;
}
