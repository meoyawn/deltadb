// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::subagent_coordinator::SubagentExecutionCoordinator>::new
// Address: 0x10230c244; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator3new(unsigned long a0,unsigned long a1)
{
  unsigned long v1; // d0 | ram 0x10961dd38
  unsigned long v2; // q0 | ram 0x10961dd40
  unsigned long v3; // d1 | ram 0x10961dd48
  unsigned long v4; // q1 | ram 0x10961dd50
  struct_12 *v5; // x0 | x21
  long v6; // x0
  long v7; // x1
  unsigned long *v8; // x22 | x8
  unsigned __int128 v9; // x1:x0
  
  v5 = (struct_12 *)(*dat_1099fcff8)();
  if (v5->field_0x10 != '\x01') { // branch-flip
    v9 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v7 = SUB168(v9,8);
    v6 = SUB168(v9,0);
    v5->field_0x8 = v7;
    v5->field_0x10 = 1;
  }
  else {
    v6 = v5->field_0x0;
    v7 = v5->field_0x8;
  }
  v5->field_0x0 = v6 + 4;
  v8[0x22] = a0;
  v8[0x23] = a1;
  v4 = dat_10961dd50;
  v3 = dat_10961dd48;
  v2 = dat_10961dd40;
  v1 = dat_10961dd38;
  v8[10] = dat_10961dd38;
  v8[0xb] = v2;
  v8[0xc] = v3;
  v8[0xd] = v4;
  v8[0xe] = v6;
  v8[0xf] = v7;
  *v8 = 0;
  v8[1] = 8;
  v8[2] = 0;
  v8[3] = 0;
  v8[0x10] = v1;
  v8[0x11] = v2;
  v8[0x12] = v3;
  v8[0x13] = v4;
  v8[0x14] = v6 + 1;
  v8[0x15] = v7;
  v8[0x16] = v1;
  v8[0x17] = v2;
  v8[0x18] = v3;
  v8[0x19] = v4;
  v8[0x1a] = v6 + 2;
  v8[0x1b] = v7;
  v8[0x1c] = v1;
  v8[0x1d] = v2;
  v8[0x1e] = v3;
  v8[0x1f] = v4;
  v8[0x20] = v6 + 3;
  v8[0x21] = v7;
  *(char *)&v8[5] = 2;
  v8[0x24] = 1;
  return;
}
