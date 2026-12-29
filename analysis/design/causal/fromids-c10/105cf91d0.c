// Generated c pseudocode; not original source.
// Address: 0x105cf91d0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtNtCshxvaOLs88l5_5alloc3vec3VecNtB6_12DeltaBatchIdEEB8_(unsigned long *a0,unsigned long *a1)
{
  char v1 [16]; // q0 | stack - 0x50 | stack - 0xa0
  char v2 [16]; // d0 | q0 | sp | stack - 0x30 | stack - 0x50 | stack - 0xa0 | x1 | x10 | x11 | x8
  char v3 [16]; // q0 | stack - 0x50 | stack - 0xa0
  long v4; // stack - 0x68 | stack - 0x70 | x9
  char v5; // stack - 0x21
  char v6 [16]; // d1 | q1 | stack - 0x40 | stack - 0x90
  unsigned long v7; // stack - 0x30 | stack - 0x80 | x8
  long v8; // stack - 0x68
  unsigned long v9; // stack - 0x60 | x8
  long v10; // stack - 0x58 | x10
  char v11 [16]; // q1 | stack - 0x40
  unsigned long v12; // stack - 0x30 | x8
  
  v9 = *a1;
  v4 = a1[1];
  v10 = v4 + a1[2] * 0x20;
  v12 = 0;
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterBJ_EEBN_(v3,&v4);
  v7 = v12;
  memcpy(&v2,&v3,0x10);
  memcpy(&v1,&v2,0x10);
  memcpy(&v6,&v11,0x10);
  *(unsigned long *)v2 = SUB168(*(unsigned __int128 *)v3,0);
  *(unsigned long *)&v2[8] = SUB168(*(unsigned __int128 *)v3,8);
  if (v12 <= 1) {
    *(unsigned long *)&v2[8] = v12;
    *(char **)v2 = v2;
  }
  if (2 <= *(unsigned long *)&v2[8]) {
    if (0x15 <= *(unsigned long *)&v2[8]) // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNvYBZ_NtNtB8_3cmp10PartialOrd2ltINtNtCshxvaOLs88l5_5alloc3vec3VecBZ_EEB13_(*(char **)v2,*(unsigned long *)&v2[8],&v5);
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(*(char **)v2,*(unsigned long *)&v2[8],1,&v5);
    }
  }
  __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E8dedup_byNCNvB2_5dedup0EBN_(v2);
  *a0 = (unsigned long)*(unsigned long *)v2;
  a0[1] = *(unsigned long *)&v2[8];
  a0[2] = *(unsigned long *)v6;
  a0[3] = *(unsigned long *)&v6[8];
  a0[4] = v7;
  return;
}
