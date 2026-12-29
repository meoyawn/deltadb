// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::toast::StatusToast>::icon
// Address: 0x103b6b6c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_NtCs5yj3heXl1W2_12delta_common5toastNtB5_11StatusToast4icon(long *a0,long *a1,long *a2)
{
  long v1; // d0 | tmp_ldxn | x10 | x9
  long *v2; // x10
  long v3; // q0
  long v4; // d1 | q1
  long v5; // q1
  long v6; // d2
  long v7; // q2
  long v8; // d3
  long v9; // q3
  long v10; // d4
  long v11; // q4
  long v12; // d5
  long v13; // q5
  long v14; // q6
  long v15; // d7
  long v16; // q7
  
  v1 = *a1;
  if (v1 != -1) {
    if ((v1) && (v1 == 1)) {
      v1 = *(long *)a1[1];
      *(long *)a1[1] = v1 + -1;
      LORelease();
      if (v1 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs82bWklYMk3w_3std4path4PathE9drop_slowCs4Xl2xw3ZkfK_11zeta_prompt(&a1[1]);
      }
    }
    else if (0x19 <= *(unsigned char *)&a1[1]) {
      v2 = (long *)a1[2];
      v1 = *v2;
      *v2 = v1 + -1;
      LORelease();
      if (v1 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&a1[2]);
      }
    }
  }
  v1 = a2[4];
  v3 = a2[5];
  v4 = a2[6];
  v5 = a2[7];
  a1[4] = v1;
  a1[5] = v3;
  a1[6] = v4;
  a1[7] = v5;
  v6 = a2[8];
  v7 = a2[9];
  v8 = a2[10];
  v9 = a2[0xb];
  a1[8] = v6;
  a1[9] = v7;
  a1[10] = v8;
  a1[0xb] = v9;
  v10 = *a2;
  v11 = a2[1];
  v12 = a2[2];
  v13 = a2[3];
  *a1 = v10;
  a1[1] = v11;
  a1[2] = v12;
  a1[3] = v13;
  v14 = a1[0x11];
  v15 = a1[0x12];
  v16 = a1[0x13];
  a0[0x10] = a1[0x10];
  a0[0x11] = v14;
  a0[0x12] = v15;
  a0[0x13] = v16;
  a0[0x14] = a1[0x14];
  *a0 = v10;
  a0[1] = v11;
  a0[2] = v12;
  a0[3] = v13;
  a0[4] = v1;
  a0[5] = v3;
  a0[6] = v4;
  a0[7] = v5;
  a0[8] = v6;
  a0[9] = v7;
  a0[10] = v8;
  a0[0xb] = v9;
  v4 = a1[0xd];
  v1 = a1[0xe];
  v3 = a1[0xf];
  a0[0xc] = a1[0xc];
  a0[0xd] = v4;
  a0[0xe] = v1;
  a0[0xf] = v3;
  return;
}
