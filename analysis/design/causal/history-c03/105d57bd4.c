// Generated c pseudocode; not original source.
// Address: 0x105d57bd4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion5union(unsigned long *a0,unsigned long *a1)
{
  unsigned long v1; // x1 | x10 | x11 | x8 | x9
  unsigned long *v2; // x0 | x1 | x10 | x19 | x9
  char v3; // stack - 0x21
  
  v1 = a1[1];
  v2 = (unsigned long *)*a1;
  if ((unsigned long)a1[4] <= 1) {
    v1 = a1[4];
    v2 = a1;
  }
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1G_8adapters6copied6CopiedINtNtNtB1I_5slice4iter4IterBJ_EEEBN_(a0,v2,&v2[v1 * 4]);
  v1 = a0[1];
  v2 = (unsigned long *)*a0;
  if ((unsigned long)a0[4] <= 1) {
    v1 = a0[4];
    v2 = a0;
  }
  if (2 <= v1) {
    if (0x15 <= v1) {
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNvYBT_NtNtB8_3cmp10PartialOrd2ltEBX_(v2,v1,&v3);
      __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E8dedup_byNCNvB2_5dedup0EBN_(a0);
      return;
    }
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(v2,v1,1,&v3);
    __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E8dedup_byNCNvB2_5dedup0EBN_(a0);
    return;
  }
  __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E8dedup_byNCNvB2_5dedup0EBN_(a0);
  return;
}
