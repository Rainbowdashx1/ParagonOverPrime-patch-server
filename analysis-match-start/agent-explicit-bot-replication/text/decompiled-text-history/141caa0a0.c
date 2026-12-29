// Requested: 141caa0a0
// Entry: 141caa0a0
// End: 141caa0db
// Status: ok

undefined8 * FUN_141caa0a0(longlong param_1,undefined8 *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  undefined8 *puVar5;
  undefined1 auStack_18 [8];
  longlong *plStack_10;
  
  puVar5 = (undefined8 *)FUN_141cd7470(param_1 + 8,auStack_18);
  *param_2 = *puVar5;
  lVar4 = puVar5[1];
  param_2[1] = lVar4;
  if (lVar4 != 0) {
    LOCK();
    *(int *)(lVar4 + 8) = *(int *)(lVar4 + 8) + 1;
    UNLOCK();
  }
  if (plStack_10 == (longlong *)0x0) {
    return param_2;
  }
  LOCK();
  plVar1 = plStack_10 + 1;
  lVar4 = *plVar1;
  *(int *)plVar1 = (int)*plVar1 + -1;
  UNLOCK();
  if ((int)lVar4 == 1) {
    (**(code **)*plStack_10)(plStack_10);
    LOCK();
    piVar2 = (int *)((longlong)plStack_10 + 0xc);
    iVar3 = *piVar2;
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (iVar3 == 1) {
      (**(code **)(*plStack_10 + 8))(plStack_10,1);
    }
  }
  return param_2;
}

