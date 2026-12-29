// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::relative_time::format_relative_time
// Address: 0x103ae8070; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common13relative_time20format_relative_time(unsigned long *a0,unsigned long a1,unsigned long a2)
{
  char *v1; // stack - 0x58 | x10 | x8
  char **v2; // stack - 0x40 | x8
  char *v3; // stack - 0x50
  unsigned long v4; // x0
  unsigned long *v5; // x0
  unsigned long v6; // x0
  unsigned long v7; // stack - 0x48
  void *v8; // stack - 0x38
  char **v9; // stack - 0x30 | x8
  void *v10; // stack - 0x28
  
  v4 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive8datetimeNtB2_13NaiveDateTime21signed_duration_since(a2,a1);
  if (((long)v4 < 0) || (v4 <= 0x3b)) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1);
    if (v5) {
      *v5 = 0x776f6e207473754a;
      *a0 = 8;
      a0[1] = (unsigned long)v5;
      a0[2] = 8;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if (0xe10 <= v4) { // branch-flip
    if (0x2a2 < v4 >> 7) {
      if (0x2a2 < v4 >> 8) {
        if (v4 <= 0x93a7f) {
          __RNvNtCs5yj3heXl1W2_12delta_common13relative_time3ago(a0,v4 / 0x15180,0x10829caa9,3); // tail-call
          return;
        }
        if (v4 <= 0x278cff) {
          __RNvNtCs5yj3heXl1W2_12delta_common13relative_time3ago(a0,v4 * 0x6ef5de4d >> 0x32,"weekhour",4); // tail-call
          return;
        }
        if (v4 <= 0x1e1337f) {
          __RNvNtCs5yj3heXl1W2_12delta_common13relative_time3ago(a0,v4 * 0xcf2049a1 >> 0x35,0x10829caa4,5); // tail-call
          return;
        }
        __RNvNtCs5yj3heXl1W2_12delta_common13relative_time3ago(a0,(v4 >> 7) / 0x3c267,"yearweekhour",4); // tail-call
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v5 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
      if (v5) {
        *(char *)&v5[1] = 0x79;
        *v5 = dat_10829ca9b;
        *a0 = 9;
        a0[1] = (unsigned long)v5;
        a0[2] = 9;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
    }
    v1 = (char *)(v4 * 0x91a2b3c5 >> 0x2b);
    v3 = "hour";
    v7 = 4;
    if (0xe1 <= v4 >> 5) {
      v2 = &v1; // return-dupe
      v8 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
      v9 = &v3;
      v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      v6 = 0x1093b9cda;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v6,&v2); // return-dupe
      return;
    }
  }
  else {
    v1 = (char *)(v4 / 0x3c);
    v3 = &dat_10829caac;
    v7 = 6;
    if (0x77 < v4) {
      v2 = &v1;
      v8 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
      v9 = &v3;
      v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      v6 = 0x1093b9cda;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v6,&v2);
      return;
    }
  }
  v2 = &v3;
  v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v6 = 0x1093b9cd0;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v6,&v2);
  return;
}
