// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::ToolRegistry>::new
// Address: 0x10339985c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsd_CsjRfj4QlNGuc_5toolsNtB5_12ToolRegistry3new(void)
{
  unsigned long v1; // d0 | ram 0x109699e08
  unsigned long v2; // q0 | ram 0x109699e10
  unsigned long v3; // d1 | ram 0x109699e18
  unsigned long v4; // q1 | ram 0x109699e20
  struct_12 *v5; // x0 | x19 | x9
  long v6; // x0
  long v7; // x1
  unsigned long *v8; // x20 | x8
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
  v5->field_0x0 = v6 + 3;
  v4 = dat_109699e20;
  v3 = dat_109699e18;
  v2 = dat_109699e10;
  v1 = dat_109699e08;
  *v8 = dat_109699e08;
  v8[1] = v2;
  v8[2] = v3;
  v8[3] = v4;
  v8[4] = v6;
  v8[5] = v7;
  v8[6] = v1;
  v8[7] = v2;
  v8[8] = v3;
  v8[9] = v4;
  v8[10] = v6 + 1;
  v8[0xb] = v7;
  v8[0xc] = v1;
  v8[0xd] = v2;
  v8[0xe] = v3;
  v8[0xf] = v4;
  v8[0x10] = v6 + 2;
  v8[0x11] = v7;
  v8[0x12] = 0;
  return;
}
