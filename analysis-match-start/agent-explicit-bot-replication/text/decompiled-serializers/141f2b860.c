// Requested: 141f2b860
// Entry: 141f2b860
// End: 141f2b996
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141f2b860(longlong param_1,longlong *param_2)

{
  int iVar1;
  longlong *plVar2;
  byte bVar3;
  longlong lVar4;
  longlong lStackX_8;
  undefined8 uStackX_10;
  undefined8 auStackX_18 [2];
  
  plVar2 = *(longlong **)(*param_2 + 8);
  lStackX_8 = *(longlong *)(param_1 + 0x10);
  auStackX_18[0] = *(undefined8 *)(param_1 + 0x20);
  uStackX_10 = *(undefined8 *)(param_1 + 0x18);
  func_0x000141f6f750();
  if ((*(uint *)(lStackX_8 + 8) >> 10 & 1) != 0) {
    (**(code **)(*plVar2 + 0x170))(plVar2);
    if ((*(uint *)(param_1 + 8) >> 4 & 1) == 0) {
      if ((*(longlong *)(lStackX_8 + 0x118) != 0) && (0 < *(int *)(lStackX_8 + 0x58))) {
        (**(code **)(*plVar2 + 0x170))(plVar2);
      }
    }
  }
  if (((*(byte *)(plVar2 + 5) & 3) == 0) && ((*(byte *)((longlong)plVar2 + 0x2a) & 0x20) == 0)) {
    (**(code **)(**(longlong **)(*param_2 + 8) + 0x140))(*(longlong **)(*param_2 + 8),&uStackX_10);
    bVar3 = *(byte *)((longlong)plVar2 + 0x2a);
    if ((bVar3 & 2) == 0) {
      (**(code **)(**(longlong **)(*param_2 + 8) + 0x130))(*(longlong **)(*param_2 + 8),auStackX_18)
      ;
      bVar3 = *(byte *)((longlong)plVar2 + 0x2a);
    }
    if ((bVar3 & 8) == 0) {
      (**(code **)(**(longlong **)(*param_2 + 8) + 0x130))(*(longlong **)(*param_2 + 8),&lStackX_8);
    }
  }
  lVar4 = FUN_141e10500();
  if (lStackX_8 != lVar4) {
    FUN_141f2c320(param_1,param_2);
  }
  FUN_141e394e0(param_1,param_2);
  if ((*(byte *)(plVar2 + 5) & 1) != 0) {
    LOCK();
    _DAT_145dfcde8 = _DAT_145dfcde8 + 1;
    UNLOCK();
  }
  iVar1 = *(int *)(*(longlong *)(param_1 + 0x10) + 0x5c);
  lVar4 = (longlong)(*(int *)(*(longlong *)(param_1 + 0x10) + 0x58) + -1 + iVar1 & -iVar1);
  (**(code **)(*plVar2 + 0x10))(plVar2,lVar4,lVar4);
  return;
}

