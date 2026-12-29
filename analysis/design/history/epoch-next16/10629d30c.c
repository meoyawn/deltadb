// Generated c pseudocode; not original source.
// Address: 0x10629d30c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMso_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_23HistoryAncestorVersions8try_next(unsigned long *a0,long *a1)
{
  bool v1; // tmp
  unsigned int v2; // w11 | w21
  long v3; // stack - 0xa8 | stack - 0xb8 | w11 | x9
  char v4 [16]; // q2 | stack - 0x70
  char v5 [16]; // q0 | stack - 0x60
  unsigned long v6; // q0 | x0 | x11
  long v7; // stack - 0xb0 | x8
  unsigned long *v8; // x8
  long v9; // x9
  long v10; // x12
  unsigned long v11; // d1
  unsigned long v12; // q1
  long v13; // stack - 0xa8 | stack - 0xb0 | x8 | x9
  long v14; // stack - 0xa8 | stack - 0xb0 | x8 | x9
  unsigned long v15; // stack - 0xa0 | x10 | x9
  char v16 [16]; // q1 | stack - 0x50
  
  v7 = *a1;
  *a1 = 0;
  if (v7 == 1) {
    *a0 = 1;
    v6 = a1[2];
    a0[1] = a1[1];
    a0[2] = v6;
    v6 = a1[4];
    a0[3] = a1[3];
    a0[4] = v6;
    a0[5] = a1[5];
    return;
  }
  if (a1[9]) { // branch-flip
    v10 = a1[7];
    v9 = a1[8];
    v6 = 0;
    if ((unsigned long)a1[6] <= v9 + 1U)
      v6 = a1[6];
    a1[8] = (v9 + 1U) - v6;
    a1[9] = a1[9] + -1;
  }
  else {
    v7 = a1[0xd];
    while (!v7) {
      if (*(int *)&a1[0xe] != 1) {
        v1 = (*(unsigned char *)&a1[0x15] & 1) != 0;
        if (v1)
          *(char *)&a1[0x15] = 0;
        *a0 = (unsigned long)v1;
        a0[1] = 0;
        a0[2] = 0;
        a0[3] = 0;
        a0[4] = 0;
        a0[5] = 0;
        return;
      }
      v2 = ((unsigned int *)a1)[0x1d];
      v7 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
      if (!v7)
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bed0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      *(unsigned __int128 *)v4 = *(char (*)[16])&a1[0x13];
      *(unsigned __int128 *)v5 = *(char (*)[16])&a1[0xf];
      *(unsigned __int128 *)v16 = *(char (*)[16])&a1[0x11];
      (**(void **)(*(long *)(v7 + 0x38) + 0x70))(&v3,*(unsigned long *)(v7 + 0x30),v4,v5,1,v2,0x40);
      if ((int)v3 == -2) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bed0);
      }
      v7 = v13;
      if ((int)v3 != -1) {
        v6 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v3);
        *a0 = 2;
        a0[1] = v6;
        return;
      }
      if (v15) { // branch-flip
        v2 = *(unsigned int *)(v14 + v15 * 0x38 + -8);
        *(unsigned int *)&a1[0xe] = 1;
        ((unsigned int *)a1)[0x1d] = v2;
        if (v15 <= 0x3f) goto label_10629d410;
      }
      else {
label_10629d410:
        *(unsigned int *)&a1[0xe] = 0;
      }
      v3 = v14;
      v13 = v14;
      v15 = v14 + v15 * 0x38;
      v14 = v7;
      __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque11spec_extendINtB4_8VecDequeNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEINtB2_10SpecExtendB1h_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB2x_3map3MapINtNtNtB8_3vec9into_iter8IntoIterNtNtNtB1l_7storage7backend18StoredHistoryEpochENCNvMso_NtB1j_3dagNtB53_23HistoryAncestorVersions8try_nexts1_0ENCB4X_s2_0EE11spec_extendB1l_(&a1[10],&v3);
      v7 = a1[0xd];
    }
    v10 = a1[0xb];
    v9 = a1[0xc];
    v6 = 0;
    if ((unsigned long)a1[10] <= v9 + 1U)
      v6 = a1[10];
    a1[0xc] = (v9 + 1U) - v6;
    a1[0xd] = v7 + -1;
  }
  v8 = (unsigned long *)(v10 + v9 * 0x28);
  v6 = v8[1];
  v11 = v8[2];
  v12 = v8[3];
  a0[1] = *v8;
  a0[2] = v6;
  a0[3] = v11;
  a0[4] = v12;
  a0[5] = v8[4];
  *a0 = 1;
  return;
}
