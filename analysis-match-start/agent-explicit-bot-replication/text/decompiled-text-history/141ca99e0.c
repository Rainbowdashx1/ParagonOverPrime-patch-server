// Requested: 141ca99e0
// Entry: 141ca99e0
// End: 141ca9a04
// Status: ok

undefined8 FUN_141ca99e0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  longlong lVar5;
  undefined8 *puVar6;
  undefined1 auStack_18 [8];
  longlong *plStack_10;
  
  puVar6 = (undefined8 *)FUN_141cd7470(param_1 + 8,auStack_18);
  uVar4 = *puVar6;
  if (plStack_10 == (longlong *)0x0) {
    return uVar4;
  }
  LOCK();
  plVar1 = plStack_10 + 1;
  lVar5 = *plVar1;
  *(int *)plVar1 = (int)*plVar1 + -1;
  UNLOCK();
  if ((int)lVar5 == 1) {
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
  return uVar4;
}

