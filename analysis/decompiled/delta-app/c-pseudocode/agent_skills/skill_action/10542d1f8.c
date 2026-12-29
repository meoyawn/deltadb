// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::skill_action
// Address: 0x10542d1f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCswNYa5su7Pa_12agent_skills12skill_action(unsigned long *a0,long a1) // return-dupe
{
  unsigned long v1; // stack - 0x178 | x8
  long *v2; // stack - 0xb8 | x20 | x8
  long v3 [3]; // stack - 0x128 | stack - 0xd0 | x0 | x22
  char v4 [16]; // d0 | q0 | stack - 0x128 | stack - 0x130 | x22 | x26
  unsigned long v5; // stack - 0x70
  bool v6; // tmpzr | w24 | zr
  long v7; // x0
  undefined8 v8; // stack - 0x130 | x26 | x8
  unsigned long v9; // x25 | x9
  unsigned long *v10; // stack - 0x170 | x20 | x24
  int *v11; // stack - 0x168 | x21 | x22
  long v12; // stack - 0x128 | stack - 0xd0 | x0 | x22
  unsigned __int128 v13; // x1:x0
  unsigned long *v14; // stack - 0x170 | x20 | x24
  int *v15; // stack - 0x168 | stack - 0xe8 | x0 | x21 | x22
  long v16; // stack - 0x160 | stack - 0xe0 | x1 | x23
  unsigned long *v17; // d0 | d1 | stack - 0x120
  void *v18; // q0 | q1 | stack - 0x118
  char v19 [16]; // q1 | stack - 0x110
  char v20 [16]; // q0 | q2 | stack - 0x100
  unsigned long v21; // stack - 0xf0 | x8
  int *v22; // stack - 0x168 | stack - 0xe8 | x0 | x21 | x22
  long v23; // stack - 0x160 | stack - 0xe0 | x1 | x23
  void *v24; // stack - 0xb0
  unsigned long *v25; // d0 | stack - 0x120 | stack - 0xa8 | x8
  void *v26; // q0 | stack - 0x118 | stack - 0xa0
  char v27 [16]; // q1 | stack - 0x110 | stack - 0x98
  char v28 [16]; // q0 | stack - 0x100 | stack - 0x88
  unsigned long v29; // stack - 0x78 | stack - 0xf0 | x8
  unsigned long v30; // stack - 0x68
  
  v7 = __RNvXs0_NtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5indexeNtB5_5Index10index_into(0x1090fb985,0xc,a1 + 0x30);
  if (v7) { // branch-flip
    __RNvXs3_NtCs1zTTHmHUWdm_13serde_yaml_ng5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v1,v7);
    v9 = v1 ^ 0x8000000000000000;
    if (0 <= (long)v1)
      v9 = 5;
    if (v9 != 3) { // branch-flip
      if (v9 != 6) {
        __RNvMsi_NtNtCs1zTTHmHUWdm_13serde_yaml_ng5value2deNtB7_5Value10unexpected(v3,&v1);
        v5 = 0x1098b9ba0;
        v30 = 0x1098b9bb0;
        v24 = __RNvXNtCslyhr8wrNgdB_10serde_core2deNtB2_10UnexpectedNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v25 = &v5;
        v26 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRDNtNtCslyhr8wrNgdB_10serde_core2de8ExpectedEL_NtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
        v2 = v3;
        v12 = __RINvXs7_NtCs1zTTHmHUWdm_13serde_yaml_ng5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customNtNtCs8Mbv00yxnRz_4core3fmt9ArgumentsECswNYa5su7Pa_12agent_skills(0x10940e85a,&v2);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&v1);
        goto label_10542d374;
      }
      v10 = (unsigned long *)*v14;
      v11 = (int *)v14[1];
      v13 = __RNvNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value6tagged6nobang(v11,v14[2]);
      v17 = (unsigned long *)v14[5];
      v18 = (void *)v14[6];
      *(unsigned __int128 *)v19 = *(char (*)[16])&v14[7];
      *(unsigned __int128 *)v20 = *(char (*)[16])&v14[9];
      v21 = v14[0xb];
      *(unsigned __int128 *)v4 = *(char (*)[16])&v14[3];
      v22 = SUB168(v13,0);
      v23 = SUB168(v13,8);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x60,8);
      v15 = SUB168(v13,0);
      v16 = SUB168(v13,8);
    }
    else {
      v22 = v15;
      v23 = v16;
      *(unsigned long *)v4 = 0xffffffffffffffff;
      v10 = v14;
      v11 = v15;
    }
    v8 = *(unsigned long *)v4;
    if ((v16 != 4) || (*v15 != 0x646e616c)) {
      v6 = 1;
      v12 = __RNvYNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error15unknown_variantCswNYa5su7Pa_12agent_skills(v15,v16,0x1098b9b90,1);
      if ((long *)v8 != (long *)0xffffffffffffffff) {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(v4);
        v6 = 1;
      }
    }
    else if ((long *)*(unsigned long *)v4 != (long *)0xfffffffffffffffe) { // branch-flip
      v25 = v17;
      v26 = v18;
      memcpy(&v27,&v19,0x10);
      memcpy(&v28,&v20,0x10);
      v29 = v21;
      v2 = (long *)*(unsigned long *)v4;
      v24 = (void *)*(unsigned long *)&v4[8];
      v12 = __RNvXs2_NtNtCs1zTTHmHUWdm_13serde_yaml_ng5value2deNtB5_19VariantDeserializerNtNtCslyhr8wrNgdB_10serde_core2de13VariantAccess12unit_variant(&v2);
      v6 = v12 != 0;
    }
    else {
      v6 = 1;
      v12 = *(unsigned long *)&v4[8];
    }
    if (v10)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v10,1);
    if ((v9 != 3) && (v9 != 6))
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&v1);
    if (v6) {
label_10542d374:
      v2 = v3;
      v24 = __RNvXs4_NtCs1zTTHmHUWdm_13serde_yaml_ng5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v3[0] = v12;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4[8],0x10940ec3e,&v2);
      *(unsigned long *)v4 = 2;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v3[0]);
      a0[1] = *(unsigned long *)v4;
      a0[2] = *(unsigned long *)&v4[8];
      a0[3] = (unsigned long)v17;
      a0[4] = (unsigned long)v18;
      *a0 = 2;
      return;
    }
    v8 = 1;
  }
  else {
    v8 = 0;
  }
  *a0 = v8;
  a0[1] = v12;
  return;
}
