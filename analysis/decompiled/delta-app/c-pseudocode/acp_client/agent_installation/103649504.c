// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::agent_installation::AgentInstaller>::new
// Address: 0x103649504; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCslNuI3ivjBNK_10acp_client18agent_installationNtB2_14AgentInstaller3new(struct_141 *a0,unsigned long a1,unsigned long a2,long *a3,unsigned long a4,long *a5,unsigned long a6,unsigned long *a7)
{
  unsigned long v1; // d0 | stack - 0xa0
  long v2; // tmp_ldxn | x0 | x28 | x8
  struct_12 *v3; // x0 | x24
  struct_142 *v4; // x0
  long v5; // x1 | x27
  unsigned long v6; // d1
  unsigned long v7; // q1
  unsigned __int128 v8; // x1:x0
  unsigned long v9; // q0 | stack - 0x98
  unsigned long v10; // stack - 0x90 | x8
  undefined7 v11; // stack - 0x87
  char v12; // stack - 0x80
  unsigned long v13; // q0 | stack - 0x7f
  undefined7 v14; // stack - 0x77
  char v15; // stack - 0x70
  undefined7 v16; // stack - 0x6f
  char v17; // stack - 0x68
  undefined7 v18; // stack - 0x67
  
  v2 = *a3;
  *a3 = v2 + 1;
  if ((0 <= v2) && (v2 = *a5, *a5 = v2 + 1, 0 <= v2)) {
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v1,a7[1],a7[2],"registry.jsonmacos",0xd);
    v3 = (struct_12 *)(*dat_1099fcff8)();
    if (v3->field_0x10 != '\x01') { // branch-flip
      v8 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v5 = SUB168(v8,8);
      v2 = SUB168(v8,0);
      v3->field_0x8 = v5;
      v3->field_0x10 = 1;
    }
    else {
      v2 = v3->field_0x0;
      v5 = v3->field_0x8;
    }
    v3->field_0x0 = v2 + 1;
    v14 = SUB167(dat_1096f24c8,9);
    v13 = SUB168(dat_1096f24c8,1);
    v12 = SUB161(dat_1096f24c8,0);
    v18 = SUB167(dat_1096f24d8,9);
    v17 = SUB161(dat_1096f24d8,8);
    v16 = SUB167(dat_1096f24d8,1);
    v15 = SUB161(dat_1096f24d8,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (struct_142 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc0,8);
    if (v4) {
      v6 = *a7;
      v7 = a7[1];
      v4->field_0x0 = 1;
      v4->field_0x8 = 1;
      v4->field_0x10 = v6;
      v4->field_0x18 = v7;
      *(unsigned long *)v4->field_0x49 = CONCAT17(v12,v11);
      *(unsigned long *)&v4->field_0x49[8] = v13;
      v4->field_0x20 = a7[2];
      v4->field_0x28 = a3;
      v4->field_0x30 = a4;
      v4->field_0x38 = a5;
      v4->field_0x40 = a6;
      v4->field_0x48 = 0;
      *(unsigned long *)&v4->field_0x49[0x10] = CONCAT17(v15,v14);
      *(unsigned long *)&v4->field_0x49[0x18] = CONCAT17(v17,v16);
      v4->field_0x68 = CONCAT71(v18,v17);
      v4->field_0x70 = v2;
      v4->field_0x80 = 0;
      v4->field_0x88 = 0;
      v4->field_0x78 = v5;
      v4->field_0x90 = 0;
      v4->field_0x98 = 0;
      v4->field_0xa0 = 8;
      v4->field_0xb0 = 0;
      v4->field_0xb8 = 0;
      v4->field_0xa8 = 0;
      a0->field_0x10 = 0;
      a0->field_0x18 = 0;
      a0->field_0x20 = 0;
      a0->field_0x28 = 8;
      a0->field_0x38 = 0;
      a0->field_0x40 = 0;
      a0->field_0x30 = 0;
      a0->field_0x48 = v1;
      a0->field_0x50 = v9;
      a0->field_0x58 = v10;
      a0->field_0x60 = 0xffffffffffffffff;
      a0->field_0xc0 = 0xffffffff;
      a0->field_0xc8 = a1;
      a0->field_0xd0 = a2;
      a0->field_0xd8 = a3;
      a0->field_0xe0 = a4;
      a0->field_0xe8 = a5;
      a0->field_0xf0 = a6;
      a0->field_0xf8 = 0;
      a0->field_0x0 = (unsigned long *)v4;
      a0->field_0x8 = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc0);
  }
  (*(void *)SoftwareBreakpoint(1,0x1036496b0))(); // jump-as-call
  return;
}
