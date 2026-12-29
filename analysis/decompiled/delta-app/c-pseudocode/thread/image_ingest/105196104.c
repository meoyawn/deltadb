// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::image_ingest::ensure_image_input_byte_count
// Address: 0x105196104; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCsd3o7nXBhynO_6thread12image_ingest29ensure_image_input_byte_count(unsigned long a0)
{
  unsigned long v1; // stack - 0x38 | x0
  unsigned long *v2; // stack - 0x30 | x8
  void *v3; // stack - 0x28
  unsigned long v4; // stack - 0x20
  void *v5; // stack - 0x18
  
  if (a0 <= 0x1400000)
    return 0;
  v2 = &v1;
  v3 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v4 = 0x1090eebc8;
  v5 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v1 = a0;
  return __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109405c7b,&v2);
}
