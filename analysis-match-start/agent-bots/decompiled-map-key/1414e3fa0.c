// Entry: 1414e3fa0
// Requested addresses: 1414e3fa0
// Status: ok

undefined4 FUN_1414e3fa0(undefined8 param_1,undefined1 param_2)

{
  int iVar1;
  longlong *plVar2;
  undefined4 uVar3;
  longlong *plStack_28;
  undefined8 uStack_20;
  longlong alStack_18 [2];
  
  FUN_1414e3860(param_1,alStack_18,param_2);
  plStack_28 = (longlong *)0x0;
  uStack_20 = 0;
  FUN_141c50220(alStack_18,&plStack_28,&UNK_1445a0c2c,1);
  if ((int)uStack_20 < 2) {
    uVar3 = 5;
    iVar1 = (int)uStack_20;
    plVar2 = plStack_28;
  }
  else if ((int)plStack_28[3] == 0) {
    uVar3 = _wtoi(&UNK_1444f7a80);
    iVar1 = (int)uStack_20;
    plVar2 = plStack_28;
  }
  else {
    uVar3 = _wtoi(plStack_28[2]);
    iVar1 = (int)uStack_20;
    plVar2 = plStack_28;
  }
  for (; iVar1 != 0; iVar1 = iVar1 + -1) {
    if (*plVar2 != 0) {
      FUN_141ca4720();
    }
    plVar2 = plVar2 + 2;
  }
  if (plStack_28 != (longlong *)0x0) {
    FUN_141ca4720(plStack_28);
  }
  if (alStack_18[0] != 0) {
    FUN_141ca4720();
  }
  return uVar3;
}


