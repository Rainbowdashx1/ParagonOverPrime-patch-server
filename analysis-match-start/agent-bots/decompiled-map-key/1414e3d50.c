// Entry: 1414e3d50
// Requested addresses: 1414e3d50
// Status: ok

undefined8 * FUN_1414e3d50(undefined8 param_1,undefined8 *param_2)

{
  longlong *plVar1;
  int iVar2;
  longlong *plStack_28;
  undefined8 uStack_20;
  longlong alStack_18 [2];
  
  FUN_1414e3860(param_1,alStack_18);
  plStack_28 = (longlong *)0x0;
  uStack_20 = 0;
  FUN_141c50220(alStack_18,&plStack_28,&UNK_1445a0c2c,1);
  if ((int)uStack_20 < 1) {
    *param_2 = 0;
    param_2[1] = 0;
    *param_2 = 0;
    param_2[1] = 0;
    plVar1 = plStack_28;
    for (iVar2 = (int)uStack_20; iVar2 != 0; iVar2 = iVar2 + -1) {
      if (*plVar1 != 0) {
        FUN_141ca4720();
      }
      plVar1 = plVar1 + 2;
    }
    if (plStack_28 != (longlong *)0x0) {
      FUN_141ca4720(plStack_28);
    }
  }
  else {
    FUN_140805450(param_2,plStack_28);
    plVar1 = plStack_28;
    for (iVar2 = (int)uStack_20; iVar2 != 0; iVar2 = iVar2 + -1) {
      if (*plVar1 != 0) {
        FUN_141ca4720();
      }
      plVar1 = plVar1 + 2;
    }
    if (plStack_28 != (longlong *)0x0) {
      FUN_141ca4720(plStack_28);
    }
  }
  if (alStack_18[0] != 0) {
    FUN_141ca4720();
  }
  return param_2;
}


