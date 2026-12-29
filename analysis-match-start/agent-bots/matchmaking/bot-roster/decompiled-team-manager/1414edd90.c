// Requested: 1414edd90
// Entry: 1414edd90
// End: 1414ede00
// Status: ok

undefined1 FUN_1414edd90(undefined8 param_1,undefined8 param_2)

{
  undefined8 uVar1;
  char cVar2;
  undefined8 auStackX_18 [2];
  
  uVar1 = func_0x000141536050();
  FUN_141535380(uVar1,auStackX_18,param_2);
  uVar1 = func_0x000141536050(param_1);
  cVar2 = FUN_14153f270(uVar1,auStackX_18[0]);
  if (cVar2 != '\0') {
    uVar1 = func_0x000141536050(param_1);
    cVar2 = FUN_14153ed20(uVar1,auStackX_18[0]);
    if (cVar2 != '\0') {
      return 1;
    }
  }
  return 0;
}

