// Requested: 141b99220
// Entry: 141b99220
// End: 141b9928e
// Status: ok

void FUN_141b99220(undefined8 *param_1)

{
  undefined8 *puVar1;
  
  puVar1 = (undefined8 *)*param_1;
  if (puVar1 != (undefined8 *)0x0) {
    FUN_1415ee7e0(puVar1,param_1);
    *puVar1 = &UNK_144e057e8;
    puVar1[0x44] = &UNK_144e06028;
    puVar1[0x53] = &UNK_144e06080;
    puVar1[0x54] = &UNK_144e06098;
    puVar1[0x55] = &UNK_144e060e0;
    puVar1[0x56] = &UNK_144e06108;
  }
  return;
}

