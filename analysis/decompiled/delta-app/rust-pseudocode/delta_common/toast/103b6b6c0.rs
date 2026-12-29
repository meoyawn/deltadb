// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::toast::StatusToast>::icon
// Address: 0x103b6b6c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs5yj3heXl1W2_12delta_common5toastNtB5_11StatusToast4icon(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut i64)
{
  let mut v1: i64; // d0 | tmp_ldxn | x10 | x9
  let mut v2: *mut i64; // x10
  let mut v3: i64; // q0
  let mut v4: i64; // d1 | q1
  let mut v5: i64; // q1
  let mut v6: i64; // d2
  let mut v7: i64; // q2
  let mut v8: i64; // d3
  let mut v9: i64; // q3
  let mut v10: i64; // d4
  let mut v11: i64; // q4
  let mut v12: i64; // d5
  let mut v13: i64; // q5
  let mut v14: i64; // q6
  let mut v15: i64; // d7
  let mut v16: i64; // q7
  
  v1 = *a1;
  if v1 != -1 {
    if (v1 != 0 && (v1 == 1)) {
      v1 = *(a1[1] as *mut i64);
      *(a1[1] as *mut i64) = v1 + -1;
      LORelease();
      if v1 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs82bWklYMk3w_3std4path4PathE9drop_slowCs4Xl2xw3ZkfK_11zeta_prompt(&mut a1[1]);
      }
    }
    else if 0x19 <= *(&mut a1[1] as *mut u8) {
      v2 = a1[2] as *mut i64;
      v1 = *v2;
      *v2 = v1 + -1;
      LORelease();
      if v1 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[2]);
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
