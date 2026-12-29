// Requested: 141662620
// Entry: 141662620
// End: 141662e97
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141662620(longlong param_1,char param_2,undefined8 *param_3)

{
  longlong *plVar1;
  int *piVar2;
  uint *puVar3;
  bool bVar4;
  uint uVar5;
  undefined4 uVar6;
  longlong *plVar7;
  longlong lVar8;
  undefined8 uVar9;
  ulonglong uVar10;
  uint uVar11;
  undefined *puVar12;
  undefined8 *puVar13;
  longlong lVar14;
  longlong *plVar15;
  int iVar16;
  uint uVar17;
  uint *puVar18;
  longlong *plStack_1c0;
  undefined8 uStack_1b8;
  longlong *plStack_1b0;
  undefined8 uStack_1a8;
  longlong *plStack_1a0;
  ulonglong uStack_198;
  uint *puStack_190;
  longlong *plStack_188;
  undefined8 uStack_180;
  longlong *plStack_178;
  ulonglong uStack_170;
  uint *puStack_168;
  longlong *plStack_160;
  undefined8 uStack_158;
  int iStack_150;
  uint uStack_14c;
  uint *puStack_148;
  undefined4 uStack_140;
  uint uStack_13c;
  int iStack_138;
  undefined4 uStack_134;
  int iStack_130;
  uint uStack_12c;
  uint *puStack_128;
  undefined4 uStack_120;
  uint uStack_11c;
  int iStack_118;
  undefined4 uStack_114;
  int iStack_110;
  int iStack_10c;
  int iStack_108;
  undefined8 uStack_100;
  int iStack_f8;
  uint uStack_f4;
  uint *puStack_f0;
  undefined8 uStack_e8;
  undefined8 uStack_e0;
  undefined8 uStack_d8;
  int iStack_d0;
  uint uStack_cc;
  uint *puStack_c8;
  undefined8 uStack_c0;
  undefined8 uStack_b8;
  uint uStack_a0;
  uint uStack_9c;
  uint uStack_80;
  uint uStack_7c;
  undefined1 auStack_70 [8];
  longlong *plStack_68;
  undefined1 auStack_58 [8];
  longlong *plStack_50;
  
  plVar7 = (longlong *)FUN_141b237f0();
  lVar14 = plVar7[0x23];
  if (lVar14 == 0) {
    (**(code **)(*plVar7 + 0x3a0))(plVar7);
    lVar14 = plVar7[0x23];
    if (lVar14 == 0) {
      return;
    }
  }
  iVar16 = *(int *)(lVar14 + 0xc);
  if (iVar16 < _DAT_1461958d4) {
    uVar11 = iVar16 >> 0x1f & 0xffff;
    uVar5 = iVar16 + uVar11;
    lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
            (longlong)(int)((uVar5 & 0xffff) - uVar11) * 0x18;
  }
  else {
    lVar8 = 0;
  }
  if ((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) {
    if (param_2 == '\x01') {
      plVar7 = (longlong *)(param_1 + 0x388);
      uVar9 = FUN_1414a15a0(lVar14,auStack_70,*(int *)(param_1 + 0x390) - *(int *)(param_1 + 0x3bc))
      ;
      iVar16 = *(int *)(param_3 + 1) + -1;
      if (*(int *)(param_3 + 1) == 0) {
        puVar12 = &DAT_1444f7a80;
        iVar16 = 0;
      }
      else {
        puVar12 = (undefined *)*param_3;
      }
      uVar6 = FUN_140805110(iVar16,puVar12);
      FUN_14165ac90(plVar7,uVar6,param_3,uVar9);
      if (plStack_68 != (longlong *)0x0) {
        LOCK();
        plVar1 = plStack_68 + 1;
        lVar14 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar14 == 1) {
          (**(code **)*plStack_68)(plStack_68);
          LOCK();
          piVar2 = (int *)((longlong)plStack_68 + 0xc);
          iVar16 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar16 == 1) {
            (**(code **)(*plStack_68 + 8))(plStack_68,1);
          }
        }
      }
      plStack_1c0 = (longlong *)0x0;
      uStack_1b8 = 0;
      iStack_150 = 0;
      uStack_14c = 1;
      puVar3 = (uint *)(param_1 + 0x398);
      uStack_13c = 0;
      iStack_138 = 0;
      uVar5 = *(uint *)(param_1 + 0x3b0);
      if (uVar5 != 0) {
        puVar18 = puVar3;
        if (*(uint **)(param_1 + 0x3a8) != (uint *)0x0) {
          puVar18 = *(uint **)(param_1 + 0x3a8);
        }
        uVar11 = *puVar18;
        iStack_150 = 0;
        iStack_138 = 0;
        while (uVar11 == 0) {
          iStack_150 = iStack_150 + 1;
          iStack_138 = iStack_138 + 0x20;
          if ((int)(((int)(uVar5 - 1) >> 0x1f & 0x1fU) + (uVar5 - 1)) >> 5 < iStack_150)
          goto LAB_14166281c;
          uVar11 = puVar18[iStack_150];
        }
        uStack_14c = uVar11 - 1 & uVar11 ^ uVar11;
        uVar10 = (ulonglong)uStack_14c * 2 | 1;
        lVar14 = 0x3f;
        if (uVar10 != 0) {
          for (; uVar10 >> lVar14 == 0; lVar14 = lVar14 + -1) {
          }
        }
        uStack_13c = (int)lVar14 + -1 + iStack_138;
        if ((int)uVar5 < (int)uStack_13c) {
LAB_14166281c:
          uStack_13c = uVar5;
        }
      }
      uStack_140 = 0xffffffff;
      uStack_198 = CONCAT44(uStack_14c,iStack_150);
      plStack_188 = (longlong *)CONCAT44(uStack_13c,0xffffffff);
      uStack_180 = CONCAT44(uStack_134,iStack_138);
      iStack_f8 = iStack_150;
      uStack_f4 = uStack_14c;
      uStack_9c = *(uint *)(param_1 + 0x3b0);
      iVar16 = (int)uStack_9c >> 5;
      uStack_a0 = -1 << ((byte)uStack_9c & 0x1f);
      uVar17 = uStack_9c & 0xffffffe0;
      plStack_1a0 = plVar7;
      puStack_190 = puVar3;
      puStack_148 = puVar3;
      puStack_f0 = puVar3;
      uStack_e8 = plStack_188;
      uStack_e0 = uStack_180;
      uStack_100 = plVar7;
      uVar11 = uStack_9c;
      if (uStack_9c != uVar5) {
        puVar18 = puVar3;
        if (*(uint **)(param_1 + 0x3a8) != (uint *)0x0) {
          puVar18 = *(uint **)(param_1 + 0x3a8);
        }
        uVar11 = puVar18[iVar16] & uStack_a0;
        while (uVar11 == 0) {
          iVar16 = iVar16 + 1;
          uVar17 = uVar17 + 0x20;
          if ((int)(((int)(uVar5 - 1) >> 0x1f & 0x1fU) + (uVar5 - 1)) >> 5 < iVar16)
          goto LAB_1416628f2;
          uVar11 = puVar18[iVar16];
          uStack_a0 = 0xffffffff;
        }
        uVar10 = (ulonglong)(uVar11 - 1 & uVar11 ^ uVar11) * 2 | 1;
        lVar14 = 0x3f;
        if (uVar10 != 0) {
          for (; uVar10 >> lVar14 == 0; lVar14 = lVar14 + -1) {
          }
        }
        iStack_110 = (int)lVar14;
        uStack_9c = iStack_110 + -1 + uVar17;
        uVar11 = uStack_9c;
        if ((int)uVar5 < (int)uStack_9c) {
LAB_1416628f2:
          uStack_9c = uVar5;
          uVar11 = uVar5;
        }
      }
      while( true ) {
        if (((uStack_e8._4_4_ == uVar11) && (puStack_f0 == puVar3)) && (uStack_100 == plVar7)) {
          bVar4 = false;
        }
        else {
          bVar4 = true;
        }
        if (!bVar4) break;
        puVar13 = (undefined8 *)((longlong)(int)uStack_e8._4_4_ * 0x30 + *uStack_100);
        plStack_1a0 = (longlong *)0x0;
        iVar16 = *(int *)(puVar13 + 1);
        uVar9 = *puVar13;
        uStack_198 = CONCAT44(uStack_198._4_4_,iVar16);
        if (iVar16 == 0) {
          uStack_198 = 0;
        }
        else {
          FUN_1408132f0(&plStack_1a0,iVar16,0);
          func_0x0001443f7454(plStack_1a0,uVar9);
        }
        uVar10 = uStack_1b8;
        puStack_190 = (uint *)puVar13[2];
        plStack_188 = (longlong *)puVar13[3];
        if (plStack_188 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_188 + 1) = (int)plStack_188[1] + 1;
          UNLOCK();
        }
        uStack_180 = CONCAT44(uStack_180._4_4_,*(undefined4 *)(puVar13 + 4));
        lVar14 = (longlong)(int)uStack_1b8;
        iVar16 = (int)uStack_1b8 + 1;
        uStack_1b8 = CONCAT44(uStack_1b8._4_4_,iVar16);
        if (uStack_1b8._4_4_ < iVar16) {
          FUN_140813630(&plStack_1c0,uVar10 & 0xffffffff);
        }
        plVar1 = plStack_1a0;
        plVar15 = plStack_1c0 + lVar14 * 2;
        *plVar15 = 0;
        *(int *)(plVar15 + 1) = (int)uStack_198;
        if ((int)uStack_198 == 0) {
          *(undefined4 *)((longlong)plVar15 + 0xc) = 0;
        }
        else {
          FUN_1408132f0(plVar15,uStack_198 & 0xffffffff,0);
          func_0x0001443f7454(*plVar15,plVar1);
        }
        plVar1 = plStack_188;
        if (plStack_188 != (longlong *)0x0) {
          LOCK();
          plVar15 = plStack_188 + 1;
          lVar14 = *plVar15;
          *(int *)plVar15 = (int)*plVar15 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plStack_188)(plStack_188);
            LOCK();
            piVar2 = (int *)((longlong)plVar1 + 0xc);
            iVar16 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar16 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1,1);
            }
          }
        }
        if (plStack_1a0 != (longlong *)0x0) {
          FUN_141ca4720();
        }
        uStack_e8 = (longlong *)CONCAT44(uStack_e8._4_4_,(uint)uStack_e8 & ~uStack_f4);
        FUN_14080a650(&iStack_f8);
      }
      FUN_141bbcdd0(param_1,CONCAT71((int7)(int3)((ulonglong)uStack_e8 >> 0x28),1),&plStack_1c0);
      plVar7 = plStack_1c0;
      for (iVar16 = (int)uStack_1b8; iVar16 != 0; iVar16 = iVar16 + -1) {
        if (*plVar7 != 0) {
          FUN_141ca4720();
        }
        plVar7 = plVar7 + 2;
      }
      plVar7 = plStack_1c0;
    }
    else {
      if (param_2 != '\x02') {
        return;
      }
      plVar7 = (longlong *)(param_1 + 0x3d8);
      uVar9 = FUN_1414a15a0(lVar14,auStack_58,*(int *)(param_1 + 0x3e0) - *(int *)(param_1 + 0x40c))
      ;
      iVar16 = *(int *)(param_3 + 1) + -1;
      if (*(int *)(param_3 + 1) == 0) {
        puVar12 = &DAT_1444f7a80;
        iVar16 = 0;
      }
      else {
        puVar12 = (undefined *)*param_3;
      }
      uVar6 = FUN_140805110(iVar16,puVar12);
      FUN_14165ac90(plVar7,uVar6,param_3,uVar9);
      if (plStack_50 != (longlong *)0x0) {
        LOCK();
        plVar1 = plStack_50 + 1;
        lVar14 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar14 == 1) {
          (**(code **)*plStack_50)(plStack_50);
          LOCK();
          piVar2 = (int *)((longlong)plStack_50 + 0xc);
          iVar16 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar16 == 1) {
            (**(code **)(*plStack_50 + 8))(plStack_50,1);
          }
        }
      }
      plStack_1b0 = (longlong *)0x0;
      uStack_1a8 = 0;
      iStack_130 = 0;
      uStack_12c = 1;
      puVar3 = (uint *)(param_1 + 1000);
      uStack_11c = 0;
      iStack_118 = 0;
      uVar5 = *(uint *)(param_1 + 0x400);
      if (uVar5 != 0) {
        puVar18 = puVar3;
        if (*(uint **)(param_1 + 0x3f8) != (uint *)0x0) {
          puVar18 = *(uint **)(param_1 + 0x3f8);
        }
        uVar11 = *puVar18;
        iStack_130 = 0;
        iStack_118 = 0;
        while (uVar11 == 0) {
          iStack_130 = iStack_130 + 1;
          iStack_118 = iStack_118 + 0x20;
          if ((int)(((int)(uVar5 - 1) >> 0x1f & 0x1fU) + (uVar5 - 1)) >> 5 < iStack_130)
          goto LAB_141662bf9;
          uVar11 = puVar18[iStack_130];
        }
        uStack_12c = uVar11 - 1 & uVar11 ^ uVar11;
        uVar10 = (ulonglong)uStack_12c * 2 | 1;
        lVar14 = 0x3f;
        if (uVar10 != 0) {
          for (; uVar10 >> lVar14 == 0; lVar14 = lVar14 + -1) {
          }
        }
        iStack_10c = (int)lVar14;
        uStack_11c = iStack_10c + -1 + iStack_118;
        if ((int)uVar5 < (int)uStack_11c) {
LAB_141662bf9:
          uStack_11c = uVar5;
        }
      }
      uStack_120 = 0xffffffff;
      uStack_170 = CONCAT44(uStack_12c,iStack_130);
      plStack_160 = (longlong *)CONCAT44(uStack_11c,0xffffffff);
      uStack_158 = CONCAT44(uStack_114,iStack_118);
      iStack_d0 = iStack_130;
      uStack_cc = uStack_12c;
      uStack_7c = *(uint *)(param_1 + 0x400);
      iVar16 = (int)uStack_7c >> 5;
      uStack_80 = -1 << ((byte)uStack_7c & 0x1f);
      uVar11 = uStack_7c & 0xffffffe0;
      plStack_178 = plVar7;
      puStack_168 = puVar3;
      puStack_128 = puVar3;
      puStack_c8 = puVar3;
      uStack_c0 = plStack_160;
      uStack_b8 = uStack_158;
      uStack_d8 = plVar7;
      uVar17 = uStack_7c;
      if (uStack_7c != uVar5) {
        puVar18 = puVar3;
        if (*(uint **)(param_1 + 0x3f8) != (uint *)0x0) {
          puVar18 = *(uint **)(param_1 + 0x3f8);
        }
        uVar17 = puVar18[iVar16] & uStack_80;
        while (uVar17 == 0) {
          iVar16 = iVar16 + 1;
          uVar11 = uVar11 + 0x20;
          if ((int)(((int)(uVar5 - 1) >> 0x1f & 0x1fU) + (uVar5 - 1)) >> 5 < iVar16)
          goto LAB_141662cc3;
          uVar17 = puVar18[iVar16];
          uStack_80 = 0xffffffff;
        }
        uVar10 = (ulonglong)(uVar17 - 1 & uVar17 ^ uVar17) * 2 | 1;
        lVar14 = 0x3f;
        if (uVar10 != 0) {
          for (; uVar10 >> lVar14 == 0; lVar14 = lVar14 + -1) {
          }
        }
        iStack_108 = (int)lVar14;
        uStack_7c = iStack_108 + -1 + uVar11;
        uVar17 = uStack_7c;
        if ((int)uVar5 < (int)uStack_7c) {
LAB_141662cc3:
          uStack_7c = uVar5;
          uVar17 = uVar5;
        }
      }
      while( true ) {
        if (((uStack_c0._4_4_ == uVar17) && (puStack_c8 == puVar3)) && (uStack_d8 == plVar7)) {
          bVar4 = false;
        }
        else {
          bVar4 = true;
        }
        if (!bVar4) break;
        puVar13 = (undefined8 *)((longlong)(int)uStack_c0._4_4_ * 0x30 + *uStack_d8);
        plStack_178 = (longlong *)0x0;
        iVar16 = *(int *)(puVar13 + 1);
        uVar9 = *puVar13;
        uStack_170 = CONCAT44(uStack_170._4_4_,iVar16);
        if (iVar16 == 0) {
          uStack_170 = 0;
        }
        else {
          FUN_1408132f0(&plStack_178,iVar16,0);
          func_0x0001443f7454(plStack_178,uVar9);
        }
        uVar10 = uStack_1a8;
        puStack_168 = (uint *)puVar13[2];
        plStack_160 = (longlong *)puVar13[3];
        if (plStack_160 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_160 + 1) = (int)plStack_160[1] + 1;
          UNLOCK();
        }
        uStack_158 = CONCAT44(uStack_158._4_4_,*(undefined4 *)(puVar13 + 4));
        lVar14 = (longlong)(int)uStack_1a8;
        iVar16 = (int)uStack_1a8 + 1;
        uStack_1a8 = CONCAT44(uStack_1a8._4_4_,iVar16);
        if (uStack_1a8._4_4_ < iVar16) {
          FUN_140813630(&plStack_1b0,uVar10 & 0xffffffff);
        }
        plVar1 = plStack_178;
        plVar15 = plStack_1b0 + lVar14 * 2;
        *plVar15 = 0;
        *(int *)(plVar15 + 1) = (int)uStack_170;
        if ((int)uStack_170 == 0) {
          *(undefined4 *)((longlong)plVar15 + 0xc) = 0;
        }
        else {
          FUN_1408132f0(plVar15,uStack_170 & 0xffffffff,0);
          func_0x0001443f7454(*plVar15,plVar1);
        }
        plVar1 = plStack_160;
        if (plStack_160 != (longlong *)0x0) {
          LOCK();
          plVar15 = plStack_160 + 1;
          lVar14 = *plVar15;
          *(int *)plVar15 = (int)*plVar15 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plStack_160)(plStack_160);
            LOCK();
            piVar2 = (int *)((longlong)plVar1 + 0xc);
            iVar16 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar16 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1,1);
            }
          }
        }
        if (plStack_178 != (longlong *)0x0) {
          FUN_141ca4720();
        }
        uStack_c0 = (longlong *)CONCAT44(uStack_c0._4_4_,(uint)uStack_c0 & ~uStack_cc);
        FUN_14080a650(&iStack_d0);
      }
      FUN_141bbcdd0(param_1,CONCAT71((int7)(int3)((ulonglong)uStack_c0 >> 0x28),2),&plStack_1b0);
      plVar7 = plStack_1b0;
      iVar16 = (int)uStack_1a8;
      if ((int)uStack_1a8 != 0) {
        do {
          if (*plVar7 != 0) {
            FUN_141ca4720();
          }
          plVar7 = plVar7 + 2;
          iVar16 = iVar16 + -1;
        } while (iVar16 != 0);
        plVar7 = plStack_1b0;
      }
    }
    if (plVar7 != (longlong *)0x0) {
      FUN_141ca4720(plVar7);
    }
  }
  return;
}

