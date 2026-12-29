// Requested: 141e394e0
// Entry: 141e394e0
// End: 141e398d6
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141e394e0(longlong param_1,longlong *param_2)

{
  uint uVar1;
  longlong *plVar2;
  longlong *plVar3;
  uint *puVar4;
  char cVar5;
  int iVar6;
  int iVar7;
  longlong lVar8;
  undefined8 uVar9;
  int *piVar10;
  int *piVar11;
  longlong lVar12;
  int iStack_48;
  int iStack_44;
  int iStack_40;
  int iStack_3c;
  uint uStack_38;
  undefined1 uStack_34;
  undefined1 auStack_30 [24];
  
  plVar2 = *(longlong **)(*param_2 + 8);
  if (((*(byte *)(plVar2 + 5) & 2) == 0) && (-1 < *(char *)((longlong)plVar2 + 0x2a))) {
    if ((*(byte *)(plVar2 + 5) & 1) == 0) {
      return;
    }
    plVar3 = (longlong *)plVar2[1];
    puVar4 = (uint *)*plVar3;
    if ((uint *)plVar3[1] < puVar4 + 1) {
      uStack_38 = 0;
      (**(code **)(*plVar2 + 0x150))(plVar2,&uStack_38,4);
      if (1 < uStack_38) {
        FUN_141d79f60(plVar2);
      }
      uVar1 = uStack_38;
    }
    else {
      uVar1 = *puVar4;
      *plVar3 = (longlong)(puVar4 + 1);
    }
    if (uVar1 == 0) {
      return;
    }
    iStack_48 = 0;
    iStack_44 = 0;
    iStack_40 = 0;
    iStack_3c = 0;
    FUN_141d3b820(param_2,&iStack_48);
    lVar8 = FUN_141f6fd10(param_1);
    if ((*(uint *)(lVar8 + 0x50) >> 5 & 1) != 0) {
      return;
    }
    if ((*(uint *)(plVar2 + 6) & 0x401000) == 0x1000) {
      return;
    }
    EnterCriticalSection(0x145dfbf78);
    if (_DAT_145dfbf30 != _DAT_145dfbf5c) {
      iVar6 = FUN_141c986b0(&iStack_48,0x10);
      lVar8 = 0x145dfbf60;
      if (_DAT_145dfbf68 != 0) {
        lVar8 = _DAT_145dfbf68;
      }
      iVar6 = *(int *)(lVar8 + ((longlong)_DAT_145dfbf70 - 1U & (longlong)iVar6) * 4);
      while (iVar6 != -1) {
        piVar11 = (int *)((longlong)iVar6 * 0x20 + _DAT_145dfbf28);
        if (((iStack_44 == piVar11[1] && iStack_40 == piVar11[2]) && iStack_3c == piVar11[3]) &&
            iStack_48 == *piVar11) {
          lVar8 = (longlong)iVar6 * 0x20 + _DAT_145dfbf28;
          if (lVar8 != 0) {
            lVar8 = *(longlong *)(lVar8 + 0x10);
            goto LAB_141e39665;
          }
          break;
        }
        iVar6 = piVar11[6];
      }
    }
    lVar8 = 0;
LAB_141e39665:
    LeaveCriticalSection(0x145dfbf78);
    if (lVar8 == param_1) {
      return;
    }
    uVar9 = FUN_141d1eb40();
    cVar5 = FUN_141d52c70(uVar9,&UNK_144f306b0);
    if (cVar5 != '\0') {
LAB_141e396df:
      LOCK();
      _DAT_145dfbd20 = _DAT_145dfbd20 + 1;
      UNLOCK();
      return;
    }
    if (lVar8 != 0) {
      if ((*(uint *)(lVar8 + 8) >> 0xe & 1) == 0) goto LAB_141e396df;
      FUN_141f126f0(0x145dfbe90,lVar8);
    }
    FUN_141e1ecd0(0x145dfbe90,param_1,&iStack_48);
    LOCK();
    _DAT_145dfbd20 = _DAT_145dfbd20 + 1;
    UNLOCK();
    return;
  }
  EnterCriticalSection(0x145dfbee8);
  if (param_1 != _DAT_145dfbf10) {
    _DAT_145dfbf10 = param_1;
    FUN_140bfdc30(&DAT_145dfbe98,&uStack_38,param_1);
    if (uStack_38 != 0xffffffff) {
      lVar8 = (longlong)(int)uStack_38 * 0x20 + _DAT_145dfbe98;
      piVar11 = (int *)(lVar8 + 8);
      if (lVar8 == 0) {
        piVar11 = (int *)0x0;
      }
      if (piVar11 != (int *)0x0) {
        _DAT_145dfbf18 = *piVar11;
        iRam0000000145dfbf1c = piVar11[1];
        iRam0000000145dfbf20 = piVar11[2];
        iRam0000000145dfbf24 = piVar11[3];
        goto LAB_141e3976e;
      }
    }
    _DAT_145dfbf18 = 0;
    iRam0000000145dfbf1c = 0;
    iRam0000000145dfbf20 = 0;
    iRam0000000145dfbf24 = 0;
  }
LAB_141e3976e:
  iStack_48 = _DAT_145dfbf18;
  iStack_44 = iRam0000000145dfbf1c;
  iStack_40 = iRam0000000145dfbf20;
  iStack_3c = iRam0000000145dfbf24;
  LeaveCriticalSection(0x145dfbee8);
  cVar5 = FUN_141d7abb0(*param_2,uStack_34,
                        ((iStack_48 != 0 || iStack_44 != 0) || iStack_40 != 0) || iStack_3c != 0);
  if (cVar5 != '\0') {
    if ((*(uint *)(plVar2 + 6) & 0x400000) != 0) {
      lVar8 = (longlong)(_DAT_145ded700 % 10) * 0x50;
      iVar6 = FUN_141c986b0(&iStack_48,0x10);
      if (*(int *)(lVar8 + 0x145dfbfa8) != *(int *)(lVar8 + 0x145dfbfd4)) {
        lVar12 = lVar8 + 0x145dfbfd8;
        if (*(longlong *)(lVar8 + 0x145dfbfe0) != 0) {
          lVar12 = *(longlong *)(lVar8 + 0x145dfbfe0);
        }
        iVar7 = *(int *)(lVar12 + ((longlong)*(int *)(lVar8 + 0x145dfbfe8) - 1U & (longlong)iVar6) *
                                  4);
        if (iVar7 != -1) {
          lVar12 = *(longlong *)(lVar8 + 0x145dfbfa0);
          do {
            piVar11 = (int *)(lVar12 + (longlong)iVar7 * 0x28);
            if (((iStack_44 == *(int *)(lVar12 + 4 + (longlong)iVar7 * 0x28) &&
                 iStack_40 == piVar11[2]) && iStack_3c == piVar11[3]) && iStack_48 == *piVar11) {
              if (piVar11 != (int *)0x0) {
                piVar11 = piVar11 + 4;
                goto LAB_141e39885;
              }
              break;
            }
            iVar7 = piVar11[8];
          } while (iVar7 != -1);
        }
      }
      piVar11 = (int *)FUN_141e1f270((longlong *)(lVar8 + 0x145dfbfa0),iVar6,&iStack_48);
LAB_141e39885:
      if (((piVar11[3] == 0 && piVar11[2] == 0) && piVar11[1] == 0) && *piVar11 == 0) {
        piVar10 = (int *)FUN_141d52750(auStack_30);
        iStack_48 = *piVar10;
        iStack_44 = piVar10[1];
        iStack_40 = piVar10[2];
        iStack_3c = piVar10[3];
        *piVar11 = iStack_48;
        piVar11[1] = iStack_44;
        piVar11[2] = iStack_40;
        piVar11[3] = iStack_3c;
      }
      else {
        iStack_48 = *piVar11;
        iStack_44 = piVar11[1];
        iStack_40 = piVar11[2];
        iStack_3c = piVar11[3];
      }
    }
    FUN_141d3b820(param_2,&iStack_48);
  }
  return;
}

