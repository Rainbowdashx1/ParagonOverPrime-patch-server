// Requested: 141a581c0
// Entry: 141a581c0
// End: 141a58655
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a581c0(undefined8 *param_1,longlong param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  uint uVar5;
  int iVar6;
  longlong lVar7;
  undefined8 uVar8;
  undefined8 **ppuVar9;
  undefined8 *puVar10;
  undefined8 *puVar11;
  uint uVar12;
  char *pcVar13;
  undefined1 auStack_158 [32];
  undefined2 uStack_138;
  undefined8 *puStack_128;
  undefined8 uStack_120;
  undefined8 uStack_118;
  undefined8 uStack_110;
  undefined4 uStack_108;
  undefined4 *puStack_100;
  int iStack_f8;
  undefined1 *puStack_f0;
  undefined8 **ppuStack_e8;
  undefined8 uStack_e0;
  longlong lStack_d8;
  undefined8 *puStack_d0;
  undefined1 auStack_c8 [16];
  undefined1 auStack_b8 [24];
  undefined1 auStack_a0 [8];
  longlong *plStack_98;
  undefined1 auStack_88 [8];
  longlong *plStack_80;
  undefined4 auStack_70 [2];
  undefined4 uStack_68;
  undefined4 uStack_64;
  undefined8 *puStack_60;
  undefined8 *puStack_58;
  undefined4 uStack_50;
  char cStack_48;
  ulonglong uStack_40;
  
  uStack_40 = _DAT_146061e68 ^ (ulonglong)auStack_158;
  uStack_108 = 0;
  puStack_d0 = param_1;
  if (param_2 != 0) {
    iVar6 = *(int *)(param_2 + 0xc);
    if (iVar6 < _DAT_1461958d4) {
      uVar12 = iVar6 >> 0x1f & 0xffff;
      uVar5 = iVar6 + uVar12;
      lVar7 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar12) * 0x18;
    }
    else {
      lVar7 = 0;
    }
    if (((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) &&
       (lVar7 = func_0x0001414dc730(param_2), lVar7 != 0)) {
      iVar6 = *(int *)(lVar7 + 0xc);
      if (iVar6 < _DAT_1461958d4) {
        uVar12 = iVar6 >> 0x1f & 0xffff;
        uVar5 = iVar6 + uVar12;
        lVar7 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                (longlong)(int)((uVar5 & 0xffff) - uVar12) * 0x18;
      }
      else {
        lVar7 = 0;
      }
      if ((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) {
        puStack_f0 = auStack_b8;
        puStack_128 = &uStack_118;
        uVar8 = func_0x0001414dc730(param_2);
        ppuVar9 = (undefined8 **)FUN_141503820(uVar8,auStack_b8,param_3);
        uStack_118 = 0;
        uStack_110 = 0;
        ppuStack_e8 = ppuVar9;
        FUN_140813ba0(&uStack_118,0x13);
        iVar6 = (int)uStack_110 + 0x13;
        uStack_110 = CONCAT44(uStack_110._4_4_,iVar6);
        if (uStack_110._4_4_ < iVar6) {
          FUN_1408136b0(&uStack_118);
        }
        uStack_138 = 0x3f;
        FUN_1408b88b0(uStack_118,0x13,&UNK_144bee670);
        uVar8 = FUN_141a5c230(auStack_88,&uStack_118);
        puVar10 = (undefined8 *)FUN_141cc5630(auStack_c8,uVar8);
        auStack_70[0] = 4;
        puStack_60 = *ppuVar9;
        puStack_58 = ppuVar9[1];
        if (puStack_58 != (undefined8 *)0x0) {
          LOCK();
          *(int *)(puStack_58 + 1) = *(int *)(puStack_58 + 1) + 1;
          UNLOCK();
        }
        uStack_50 = *(undefined4 *)(ppuVar9 + 2);
        cStack_48 = '\x01';
        puStack_100 = (undefined4 *)0x0;
        iStack_f8 = 1;
        puStack_128 = puVar10;
        FUN_1408131c0(&puStack_100,1);
        *puStack_100 = auStack_70[0];
        *(ulonglong *)(puStack_100 + 2) = CONCAT44(uStack_64,uStack_68);
        *(ulonglong *)(puStack_100 + 2) = CONCAT44(uStack_64,uStack_68);
        puStack_100[2] = uStack_68;
        *(ulonglong *)(puStack_100 + 2) = CONCAT44(uStack_64,uStack_68);
        *(undefined1 *)(puStack_100 + 10) = 0;
        if (cStack_48 != '\0') {
          *(undefined8 **)(puStack_100 + 4) = puStack_60;
          *(undefined8 **)(puStack_100 + 6) = puStack_58;
          if (puStack_58 != (undefined8 *)0x0) {
            LOCK();
            *(int *)(puStack_58 + 1) = *(int *)(puStack_58 + 1) + 1;
            UNLOCK();
          }
          puStack_100[8] = uStack_50;
          *(undefined1 *)(puStack_100 + 10) = 1;
        }
        uStack_e0 = *puVar10;
        lStack_d8 = puVar10[1];
        if (lStack_d8 != 0) {
          LOCK();
          *(int *)(lStack_d8 + 8) = *(int *)(lStack_d8 + 8) + 1;
          UNLOCK();
        }
        puVar11 = (undefined8 *)FUN_141ca38d0(auStack_a0,&uStack_e0,&puStack_100);
        *param_1 = *puVar11;
        lVar7 = puVar11[1];
        param_1[1] = lVar7;
        if (lVar7 != 0) {
          LOCK();
          *(int *)(lVar7 + 8) = *(int *)(lVar7 + 8) + 1;
          UNLOCK();
        }
        *(undefined4 *)(param_1 + 2) = *(undefined4 *)(puVar11 + 2);
        uStack_108 = 2;
        if (plStack_98 != (longlong *)0x0) {
          LOCK();
          plVar4 = plStack_98 + 1;
          lVar7 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar7 == 1) {
            (**(code **)*plStack_98)(plStack_98);
            LOCK();
            piVar1 = (int *)((longlong)plStack_98 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*plStack_98 + 8))(plStack_98,1);
            }
          }
        }
        if (iStack_f8 != 0) {
          pcVar13 = (char *)(puStack_100 + 10);
          iVar6 = iStack_f8;
          do {
            if (*pcVar13 != '\0') {
              *pcVar13 = '\0';
              plVar4 = *(longlong **)(pcVar13 + -0x10);
              if (plVar4 != (longlong *)0x0) {
                LOCK();
                plVar2 = plVar4 + 1;
                lVar7 = *plVar2;
                *(int *)plVar2 = (int)*plVar2 + -1;
                UNLOCK();
                if ((int)lVar7 == 1) {
                  (**(code **)*plVar4)(plVar4);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar4 + 0xc);
                  iVar3 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar3 == 1) {
                    (**(code **)(*plVar4 + 8))(plVar4,1);
                  }
                }
              }
            }
            pcVar13 = pcVar13 + 0x30;
            iVar6 = iVar6 + -1;
          } while (iVar6 != 0);
        }
        if (puStack_100 != (undefined4 *)0x0) {
          FUN_141ca4720();
        }
        FUN_1443f2164(auStack_70,0x30,1,FUN_140805ba0);
        plVar4 = (longlong *)puVar10[1];
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar4 + 1;
          lVar7 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar7 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4,1);
            }
          }
        }
        plVar4 = ppuVar9[1];
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar4 + 1;
          lVar7 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar7 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4,1);
            }
          }
        }
        if (plStack_80 != (longlong *)0x0) {
          LOCK();
          plVar4 = plStack_80 + 1;
          lVar7 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar7 == 1) {
            (**(code **)*plStack_80)(plStack_80);
            LOCK();
            piVar1 = (int *)((longlong)plStack_80 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*plStack_80 + 8))(plStack_80,1);
            }
          }
        }
        goto LAB_141a5862c;
      }
    }
  }
  ppuStack_e8 = &puStack_128;
  puStack_128 = (undefined8 *)0x0;
  uStack_120 = 0;
  FUN_140813ba0(&puStack_128,0x16);
  iVar6 = (int)uStack_120 + 0x16;
  uStack_120 = CONCAT44(uStack_120._4_4_,iVar6);
  if (uStack_120._4_4_ < iVar6) {
    FUN_1408136b0(&puStack_128);
  }
  uStack_138 = 0x3f;
  FUN_1408b88b0(puStack_128,0x16,&UNK_144bee688);
  FUN_141a5c230(param_1,&puStack_128);
LAB_141a5862c:
  FUN_1443f1b00(uStack_40 ^ (ulonglong)auStack_158);
  return;
}

