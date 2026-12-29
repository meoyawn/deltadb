// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_ipc::open_ownership_file
// Address: 0x101f1cf10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCslVgUnQAawMN_9delta_ipc19open_ownership_file(struct_65 *a0,unsigned long a1,unsigned long a2)
{
  int v1; // stack - 0x50 | w8
  unsigned long v2; // stack - 0x3c
  unsigned long v3; // x0
  long v4; // x0
  int v5; // stack - 0x4c | w22
  unsigned long v6; // stack - 0x48 | x8
  unsigned int v7; // stack - 0x34
  
  v2 = 0x101018000000000;
  v7 = 0x10000;
  v3 = __RNvMsj_NtCs82bWklYMk3w_3std2fsNtB5_11OpenOptions5__open(&v1,&v2,a1,a2);
  if (v1 == 1) {
    a0->field_0x8 = v6;
    a0->field_0x0 = 1;
    return v3;
  }
  v4 = __RNvNtNtCs82bWklYMk3w_3std3sys2fs15set_permissions(a1,a2,0x180);
  if (v4) {
    a0->field_0x8 = v4;
    a0->field_0x0 = 1;
    return (unsigned int)close(v5);
  }
  a0->field_0x0 = 0;
  a0->field_0x4 = v5;
  return 0;
}
