// Entry: 143d94df0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143d94df0(longlong param_1)

{
  longlong *plVar1;
  
  FUN_14358efe0();
  plVar1 = *(longlong **)(param_1 + 0x2d8);
  if (plVar1 != (longlong *)0x0) {
    (**(code **)(*plVar1 + 0x438))(plVar1,param_1,0x110,_DAT_1462f839c,0);
  }
  return;
}


