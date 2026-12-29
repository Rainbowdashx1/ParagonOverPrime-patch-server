// Requested: 141f315c0
// Entry: 141f315c0
// End: 141f315f5
// Status: ok

void FUN_141f315c0(undefined8 *param_1)

{
  undefined8 *puVar1;
  
  puVar1 = (undefined8 *)*param_1;
  if (puVar1 != (undefined8 *)0x0) {
    FUN_141f63f90(puVar1,param_1);
    *(undefined4 *)(puVar1 + 6) = 1;
    puVar1[9] = 0;
    *puVar1 = &UNK_144f39ba8;
  }
  return;
}

