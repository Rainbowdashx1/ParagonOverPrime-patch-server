// Entry: 14176a600
// Status: ok

/* WARNING: Removing unreachable block (ram,0x00014176b172) */
/* WARNING: Removing unreachable block (ram,0x00014176b183) */
/* WARNING: Removing unreachable block (ram,0x00014176b187) */
/* WARNING: Removing unreachable block (ram,0x00014176b339) */
/* WARNING: Heritage AFTER dead removal. Example location: s0xfffffffffffffe28 : 0x00014176b33d */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WARNING: Restarted to delay deadcode elimination for space: stack */

void FUN_14176a600(longlong *param_1)

{
  int *piVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  char cVar6;
  uint uVar7;
  int iVar8;
  undefined8 uVar9;
  longlong lVar10;
  longlong lVar11;
  longlong lVar12;
  longlong *plVar13;
  undefined8 uVar14;
  undefined8 *puVar15;
  longlong lVar16;
  undefined4 *puVar17;
  uint uVar18;
  longlong *plVar19;
  int iVar20;
  ulonglong uVar21;
  longlong *plVar22;
  float fVar23;
  float fVar24;
  float fVar25;
  undefined1 auStack_478 [32];
  undefined4 *puStack_458;
  undefined8 *puStack_450;
  float afStack_448 [2];
  float fStack_440;
  float fStack_43c;
  float fStack_438;
  undefined4 uStack_430;
  undefined1 uStack_42c;
  undefined8 *puStack_428;
  undefined8 uStack_420;
  undefined8 uStack_418;
  undefined8 uStack_410;
  undefined8 uStack_408;
  undefined8 uStack_400;
  undefined8 uStack_3f8;
  undefined8 uStack_3f0;
  undefined8 uStack_3e8;
  longlong *plStack_3e0;
  uint uStack_3d8;
  int iStack_3d4;
  longlong *plStack_3d0;
  longlong lStack_3c8;
  undefined4 uStack_3c0;
  undefined4 uStack_3bc;
  undefined8 uStack_3b8;
  longlong lStack_3b0;
  longlong *plStack_3a8;
  undefined8 uStack_3a0;
  longlong *plStack_398;
  int iStack_390;
  longlong *plStack_388;
  int iStack_380;
  undefined1 auStack_378 [8];
  longlong *plStack_370;
  undefined1 auStack_360 [8];
  undefined1 auStack_358 [16];
  undefined8 uStack_348;
  undefined8 uStack_340;
  undefined8 uStack_338;
  undefined8 uStack_330;
  undefined8 uStack_328;
  undefined8 uStack_320;
  undefined8 uStack_318;
  undefined8 uStack_310;
  undefined8 uStack_308;
  undefined8 uStack_300;
  undefined8 uStack_2f8;
  ulonglong uStack_2f0;
  undefined8 uStack_2e8;
  undefined8 uStack_2e0;
  undefined8 uStack_2d8;
  undefined8 uStack_2d0;
  undefined8 uStack_2c8;
  undefined8 uStack_2b8;
  undefined8 uStack_2b0;
  undefined1 uStack_2a8;
  undefined *puStack_298;
  undefined8 auStack_288 [6];
  undefined1 uStack_258;
  undefined1 auStack_248 [8];
  longlong *plStack_240;
  undefined1 auStack_230 [8];
  longlong *plStack_228;
  undefined1 uStack_218;
  undefined1 uStack_217;
  undefined8 uStack_210;
  undefined1 uStack_208;
  undefined *puStack_1f8;
  undefined8 uStack_1f0;
  longlong *plStack_1e8;
  undefined8 uStack_1e0;
  undefined8 uStack_1d8;
  undefined4 uStack_1d0;
  undefined4 uStack_1cc;
  undefined4 uStack_1c8;
  undefined4 uStack_1c4;
  undefined4 uStack_1c0;
  undefined4 uStack_1bc;
  undefined1 uStack_1b8;
  undefined8 uStack_1a8;
  undefined8 uStack_1a0;
  undefined8 uStack_198;
  undefined8 uStack_190;
  undefined8 uStack_180;
  undefined4 uStack_178;
  undefined4 uStack_174;
  undefined4 uStack_170;
  undefined4 uStack_16c;
  undefined8 uStack_168;
  longlong lStack_160;
  float fStack_158;
  float fStack_154;
  float fStack_150;
  undefined4 uStack_14c;
  uint uStack_148;
  uint uStack_144;
  uint uStack_140;
  uint uStack_13c;
  undefined8 uStack_138;
  undefined8 uStack_130;
  undefined4 uStack_128;
  undefined2 uStack_124;
  undefined1 uStack_122;
  undefined4 uStack_120;
  undefined1 uStack_11c;
  undefined1 uStack_11a;
  longlong lStack_f8;
  undefined4 uStack_f0;
  undefined4 uStack_ec;
  longlong lStack_d8;
  undefined4 uStack_d0;
  undefined4 uStack_cc;
  undefined8 uStack_c8;
  longlong lStack_c0;
  float fStack_b8;
  float fStack_b4;
  float fStack_b0;
  undefined4 uStack_ac;
  uint uStack_a8;
  uint uStack_a4;
  uint uStack_a0;
  uint uStack_9c;
  undefined8 uStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined4 uStack_78;
  undefined4 uStack_74;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  undefined4 uStack_68;
  undefined4 uStack_64;
  undefined4 uStack_60;
  undefined4 uStack_5c;
  ulonglong uStack_58;
  
  uStack_58 = _DAT_146061e68 ^ (ulonglong)auStack_478;
  uVar9 = (**(code **)(*param_1 + 0x160))();
  lVar10 = FUN_141a57e40(uVar9);
  if (lVar10 != 0) {
    iVar8 = *(int *)(lVar10 + 0xc);
    if (iVar8 < _DAT_1461958d4) {
      uVar18 = iVar8 >> 0x1f & 0xffff;
      uVar7 = iVar8 + uVar18;
      lVar11 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
               (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
    }
    else {
      lVar11 = 0;
    }
    if ((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) {
      FUN_1417324b0(lVar10,&plStack_388,0);
      plVar13 = plStack_388 + iStack_380;
      for (plVar19 = plStack_388; plVar19 != plVar13; plVar19 = plVar19 + 1) {
        lVar10 = *plVar19;
        if (lVar10 != 0) {
          iVar8 = *(int *)(lVar10 + 0xc);
          if (iVar8 < _DAT_1461958d4) {
            uVar18 = iVar8 >> 0x1f & 0xffff;
            uVar7 = iVar8 + uVar18;
            lVar11 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                     (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
          }
          else {
            lVar11 = 0;
          }
          if ((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) {
            FUN_141622b90(lVar10,param_1);
          }
        }
      }
      if (plStack_388 != (longlong *)0x0) {
        FUN_141ca4720(plStack_388);
      }
    }
  }
  plStack_3e0 = (longlong *)0x0;
  uVar21 = 0;
  uStack_3d8 = 0;
  iVar8 = 0;
  iStack_3d4 = 0;
  uVar9 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar10 = FUN_1416fe090(uVar9);
  if (lVar10 != 0) {
    uVar9 = (**(code **)(*param_1 + 0x160))(param_1);
    FUN_1416f6540(&plStack_398,uVar9);
    if (0 < iStack_390) {
      plVar13 = plStack_398 + iStack_390;
      for (plVar19 = plStack_398; plVar19 != plVar13; plVar19 = plVar19 + 1) {
        lVar10 = *(longlong *)(*plVar19 + 0xa0);
        if (lVar10 != 0) {
          lVar11 = FUN_141c30700();
          if (((*(int *)(lVar11 + 0x38) <= *(int *)(*(longlong *)(lVar10 + 0x10) + 0x38)) &&
              (*(longlong *)
                (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
                (longlong)*(int *)(lVar11 + 0x38) * 8) == lVar11 + 0x30)) &&
             (*(char *)(lVar10 + 800) != '\0')) {
            iVar20 = (int)uVar21;
            uStack_3d8 = iVar20 + 1;
            if (iVar8 < (int)uStack_3d8) {
              FUN_1408133f0(&plStack_3e0,uVar21);
              iVar8 = iStack_3d4;
            }
            uVar21 = (ulonglong)uStack_3d8;
            plStack_3e0[iVar20] = lVar10;
          }
        }
      }
    }
    if (plStack_398 != (longlong *)0x0) {
      FUN_141ca4720(plStack_398);
    }
    if (0 < (int)uVar21) {
      plVar13 = plStack_3e0;
      do {
        FUN_141c31e80(*plVar13,*(undefined1 *)(*plVar13 + 0x3dc));
        plVar13 = plVar13 + 1;
        uVar21 = uVar21 - 1;
      } while (uVar21 != 0);
    }
  }
  lVar10 = 0;
  lVar11 = param_1[0x45];
  if (lVar11 == 0) goto LAB_14176b8e1;
  lVar12 = FUN_141aef960();
  if ((*(int *)(*(longlong *)(lVar11 + 0x10) + 0x38) < *(int *)(lVar12 + 0x38)) ||
     (*(longlong *)
       (*(longlong *)(*(longlong *)(lVar11 + 0x10) + 0x30) + (longlong)*(int *)(lVar12 + 0x38) * 8)
      != lVar12 + 0x30)) goto LAB_14176b8e1;
  if (*(char *)(lVar11 + 0x459) == '\0') {
    puStack_428 = &uStack_410;
    uStack_410 = 0;
    uStack_408 = 0;
    FUN_140813ba0(&uStack_410,10);
    iVar8 = (int)uStack_408 + 10;
    uStack_408 = CONCAT44(uStack_408._4_4_,iVar8);
    if (uStack_408._4_4_ < iVar8) {
      FUN_1408136b0(&uStack_410);
    }
    FUN_141c6cfd0(uStack_410,&UNK_144bc1dc8,0x14);
    FUN_141a5c230(auStack_378,&uStack_410);
    if (*(char *)(lVar11 + 0x5dc) == '\0') {
      puStack_428 = &uStack_400;
      uStack_400 = 0;
      uStack_3f8 = 0;
      FUN_140813ba0(&uStack_400,0x1c);
      iVar8 = (int)uStack_3f8 + 0x1c;
      uStack_3f8 = CONCAT44(uStack_3f8._4_4_,iVar8);
      if (uStack_3f8._4_4_ < iVar8) {
        FUN_1408136b0(&uStack_400);
      }
      FUN_141c6cfd0(uStack_400,&UNK_144bc1de0,0x38);
      uVar9 = FUN_141a5c230(auStack_248,&uStack_400);
      FUN_141ae2c10(param_1,uVar9,auStack_378);
      plStack_228 = plStack_240;
LAB_14176abc5:
      plVar13 = plStack_370;
      if (plStack_228 != (longlong *)0x0) {
        LOCK();
        plVar19 = plStack_228 + 1;
        lVar10 = *plVar19;
        *(int *)plVar19 = (int)*plVar19 + -1;
        UNLOCK();
        if ((int)lVar10 == 1) {
          (**(code **)*plStack_228)(plStack_228);
          LOCK();
          piVar1 = (int *)((longlong)plStack_228 + 0xc);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          plVar13 = plStack_370;
          if (iVar8 == 1) {
            (**(code **)(*plStack_228 + 8))(plStack_228,1);
            plVar13 = plStack_370;
          }
        }
      }
    }
    else {
      plVar13 = (longlong *)FUN_14178f2c0(lVar11,auStack_360);
      if (*plVar13 == 0) {
        puStack_428 = &uStack_3f0;
        uStack_3f0 = 0;
        uStack_3e8 = 0;
        FUN_140813ba0(&uStack_3f0,0x1c);
        iVar8 = (int)uStack_3e8 + 0x1c;
        uStack_3e8 = CONCAT44(uStack_3e8._4_4_,iVar8);
        if (uStack_3e8._4_4_ < iVar8) {
          FUN_1408136b0(&uStack_3f0);
        }
        FUN_141c6cfd0(uStack_3f0,&UNK_144bc1de0,0x38);
        uVar9 = FUN_141a5c230(auStack_230,&uStack_3f0);
        FUN_141ae2c10(param_1,uVar9,auStack_378);
        goto LAB_14176abc5;
      }
      lVar10 = (**(code **)(*param_1 + 0x160))(param_1);
      lVar10 = *(longlong *)(lVar10 + 0x120);
      if (lVar10 == 0) {
LAB_14176ac3f:
        lStack_3b0 = 0;
      }
      else {
        lStack_3b0 = lVar10;
        lVar12 = FUN_141ad0c00();
        if ((*(int *)(*(longlong *)(lVar10 + 0x10) + 0x38) < *(int *)(lVar12 + 0x38)) ||
           (*(longlong *)
             (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar12 + 0x38) * 8) != lVar12 + 0x30)) goto LAB_14176ac3f;
      }
      lVar10 = param_1[0xfa];
      if (lVar10 == 0) {
LAB_14176ac9f:
        uVar9 = (**(code **)(*param_1 + 0x160))(param_1);
        lVar10 = func_0x000141445560(uVar9);
        if (lVar10 != 0) {
          FUN_1414531b0(lVar10,lVar11,1);
        }
        uVar9 = (**(code **)(*param_1 + 0x160))(param_1);
        puStack_458 = (undefined4 *)((ulonglong)puStack_458 & 0xffffffffffffff00);
        FUN_141a58d60(&uStack_c8,uVar9,*(undefined1 *)(lVar11 + 0x42a),0);
        lVar10 = param_1[0xfa];
        if (lVar10 != 0) {
          iVar8 = *(int *)(lVar10 + 0xc);
          if (iVar8 < _DAT_1461958d4) {
            uVar18 = iVar8 >> 0x1f & 0xffff;
            uVar7 = iVar8 + uVar18;
            lVar12 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                     (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
          }
          else {
            lVar12 = 0;
          }
          if ((*(uint *)(lVar12 + 8) >> 0x1d & 1) == 0) {
            func_0x0001415c4a90(lVar10,0);
            uVar9 = (**(code **)(*param_1 + 0x160))(param_1);
            fVar23 = (float)FUN_141a5d0d0(uVar9);
            fVar25 = *(float *)(lVar11 + 0x410);
            uVar9 = (**(code **)(*param_1 + 0x160))(param_1);
            fVar24 = (float)FUN_141a5d0d0(uVar9);
            FUN_141ae0f30(param_1,*(float *)(lVar11 + 0x414) - fVar24,fVar23 - fVar25);
            FUN_141ae1950(param_1,param_1[0xfa],*(undefined1 *)(param_1[0xfa] + 0xafc));
            uVar9 = (**(code **)(*param_1 + 0x160))(param_1);
            lVar10 = func_0x000143a637b0(uVar9,0);
            if (lVar10 != 0) {
              lVar12 = FUN_141b6f910();
              if (((*(int *)(lVar12 + 0x38) <= *(int *)(*(longlong *)(lVar10 + 0x10) + 0x38)) &&
                  (*(longlong *)
                    (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
                    (longlong)*(int *)(lVar12 + 0x38) * 8) == lVar12 + 0x30)) &&
                 (cVar6 = func_0x0001415c8f40(lVar10), cVar6 != '\0')) {
                FUN_141ae1dd0(param_1,lVar11 + 0x618);
              }
            }
            lVar10 = (**(code **)(*param_1 + 0x160))(param_1);
            plVar19 = *(longlong **)(*(longlong *)(lVar10 + 0x120) + 0x238);
            plVar13 = plVar19 + *(int *)(*(longlong *)(lVar10 + 0x120) + 0x240);
            for (; plVar19 != plVar13; plVar19 = plVar19 + 1) {
              lVar10 = *plVar19;
              if (lVar10 == 0) {
LAB_14176ae6b:
                lVar10 = 0;
              }
              else {
                lVar12 = FUN_141aef960();
                if ((*(int *)(*(longlong *)(lVar10 + 0x10) + 0x38) < *(int *)(lVar12 + 0x38)) ||
                   (*(longlong *)
                     (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
                     (longlong)*(int *)(lVar12 + 0x38) * 8) != lVar12 + 0x30)) goto LAB_14176ae6b;
              }
              FUN_141ae0df0(param_1,lVar10,*(undefined1 *)(lVar10 + 0x45a));
            }
            lVar10 = param_1[0xfa];
            if (lVar10 != 0) {
              iVar8 = *(int *)(lVar10 + 0xc);
              if (iVar8 < _DAT_1461958d4) {
                uVar18 = iVar8 >> 0x1f & 0xffff;
                uVar7 = iVar8 + uVar18;
                lVar12 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                         (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
              }
              else {
                lVar12 = 0;
              }
              if ((((*(uint *)(lVar12 + 8) >> 0x1d & 1) == 0) &&
                  (cVar6 = func_0x0001416fb840(*(undefined8 *)(lVar10 + 0x788)), cVar6 != '\0')) &&
                 (fVar25 = (float)FUN_1416fe1e0(*(undefined8 *)(param_1[0xfa] + 0x788)),
                 0.0 < fVar25)) {
                func_0x0001438b2a90(param_1[0x45],1);
                uStack_168 = uStack_c8;
                lStack_160 = lStack_c0;
                fStack_158 = fStack_b8;
                fStack_154 = fStack_b4;
                fStack_150 = fStack_b0;
                uStack_14c = uStack_ac;
                uStack_148 = uStack_a8;
                uStack_144 = uStack_a4;
                uStack_140 = uStack_a0;
                uStack_13c = uStack_9c;
                FUN_14177c4e0(param_1,&uStack_168);
                FUN_14175fd20(param_1);
                FUN_1417167e0(*(undefined8 *)(param_1[0xfa] + 0x788),param_1,fVar25,0);
                (**(code **)(*param_1 + 0x12a0))(param_1,param_1[0xfa],1);
                FUN_141ae0f80(param_1);
                plStack_3d0 = (longlong *)0x0;
                lStack_3c8 = 0;
                uVar9 = FUN_141c30450();
                uVar14 = (**(code **)(*param_1 + 0x160))(param_1);
                FUN_14361bdd0(uVar14,uVar9,&plStack_3d0);
                plVar13 = plStack_3d0 + (int)lStack_3c8;
                for (plVar19 = plStack_3d0; plVar19 != plVar13; plVar19 = plVar19 + 1) {
                  lVar10 = *plVar19;
                  if (lVar10 != 0) {
                    lVar11 = FUN_141c30450();
                    if (((*(int *)(lVar11 + 0x38) <= *(int *)(*(longlong *)(lVar10 + 0x10) + 0x38))
                        && (*(longlong *)
                             (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
                             (longlong)*(int *)(lVar11 + 0x38) * 8) == lVar11 + 0x30)) &&
                       (fVar25 = (float)FUN_1416042d0(lVar10), 0.0 < fVar25)) {
                      FUN_141ae0e40(param_1,lVar10,fVar25);
                    }
                  }
                }
                plVar13 = plStack_370;
                if (plStack_3d0 != (longlong *)0x0) {
                  FUN_141ca4720(plStack_3d0);
                  plVar13 = plStack_370;
                }
                goto joined_r0x00014176b8ab;
              }
            }
          }
        }
        uVar5 = uStack_1bc;
        uVar4 = uStack_1c0;
        uVar3 = uStack_1cc;
        uVar2 = uStack_1d0;
        uStack_217 = 1;
        if (lStack_3b0 != 0) {
          uStack_217 = *(undefined1 *)(lStack_3b0 + 900);
        }
        uStack_1b8 = 1;
        uStack_218 = *(undefined1 *)(lVar11 + 0x42a);
        uStack_98 = 0;
        uStack_90 = uStack_1f0;
        uStack_88 = 0;
        uStack_80 = uStack_1e0;
        uStack_78 = (undefined4)uStack_1d8;
        uStack_74 = uStack_1d8._4_4_;
        uStack_70 = uStack_1d0;
        uStack_6c = uStack_1cc;
        uStack_68 = uStack_1c8;
        uStack_64 = uStack_1c4;
        uStack_60 = uStack_1c0;
        uStack_5c = uStack_1bc;
        uStack_180._0_4_ = SUB84(param_1,0);
        uStack_1d0 = (undefined4)uStack_180;
        uStack_180._4_4_ = (undefined4)((ulonglong)param_1 >> 0x20);
        uStack_1cc = uStack_180._4_4_;
        uStack_1d8._0_4_ = 0x444fa268;
        uStack_1d8._4_4_ = 1;
        uStack_178 = (undefined4)lVar11;
        uStack_174 = (undefined4)((ulonglong)lVar11 >> 0x20);
        uStack_1c8 = uStack_178;
        uStack_1c4 = uStack_174;
        uStack_1c0 = uStack_170;
        uStack_1bc = uStack_16c;
        uStack_1a8 = 0;
        uStack_1a0 = uStack_1f0;
        uStack_198 = 0;
        uStack_190 = uStack_1e0;
        uStack_180 = CONCAT44(uVar3,uVar2);
        uStack_170 = uVar4;
        uStack_16c = uVar5;
        uStack_88 = 0;
        uStack_98 = 0;
        uStack_198 = 0;
        uStack_1a8 = 0;
        uStack_1b8 = 1;
        uStack_1d8._4_4_ = 1;
        uStack_1d8._0_4_ = 0x444fa268;
        plStack_1e8 = (longlong *)0x0;
        puStack_1f8 = &UNK_141759150;
        uStack_208 = 2;
        uStack_210 = 0;
        plVar13 = (longlong *)param_1[0xfa];
        plStack_3d0 = param_1;
        lStack_3c8 = lVar11;
        if (plVar13 == (longlong *)0x0) {
LAB_14176b2e6:
          puStack_428 = &uStack_2b8;
          puStack_298 = &UNK_141759150;
          auStack_288[0] = 0;
          uStack_2b8._0_1_ = uStack_218;
          uStack_2b8._1_1_ = uStack_217;
          uStack_2b0 = uStack_210;
          uStack_2a8 = uStack_208;
          (*(code *)&UNK_140807c70)(&uStack_1d8,auStack_288);
          uStack_258 = uStack_1b8;
          uStack_168 = uStack_c8;
          lStack_160 = lStack_c0;
          fStack_158 = fStack_b8;
          fStack_154 = fStack_b4;
          fStack_150 = fStack_b0;
          uStack_14c = uStack_ac;
          uStack_148 = uStack_a8;
          uStack_144 = uStack_a4;
          uStack_140 = uStack_a0;
          uStack_13c = uStack_9c;
          puVar15 = (undefined8 *)FUN_14178f2c0(lVar11,auStack_358);
          plVar13 = (longlong *)FUN_141713f60(param_1,*puVar15,&uStack_168,&uStack_2b8);
          if (plVar13 != (longlong *)0x0) {
            lVar10 = FUN_141acd920();
            if ((*(int *)(lVar10 + 0x38) <= *(int *)(plVar13[2] + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(plVar13[2] + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8) ==
                lVar10 + 0x30)) {
              uStack_42c = 0;
              uStack_130 = 0;
              lStack_f8 = 0;
              uStack_f0 = 0;
              uStack_ec = 8;
              lStack_d8 = 0;
              uStack_d0 = 0;
              uStack_cc = 4;
              uStack_128 = 0x100;
              uStack_120 = 0;
              uStack_138 = 0;
              uStack_11a = 1;
              uStack_11c = 0;
              uStack_124 = 0;
              uStack_122 = 0;
              uStack_430 = 1;
              FUN_143493c40(&uStack_138,plVar13);
              uStack_340 = 0;
              uStack_338 = 0;
              uStack_330 = 0;
              uStack_328 = 0;
              uStack_320 = 0;
              uStack_318 = 0;
              uStack_310 = 0;
              uStack_308 = 0;
              uStack_300 = 0;
              uStack_2f8 = 0;
              uStack_2f0 = 0;
              uStack_2e8 = 0;
              uStack_2e0 = 0;
              uStack_2d8 = 0;
              uStack_2d0 = 0;
              uStack_2c8 = 0;
              uStack_348 = 0x3f80000000000000;
              fStack_440 = fStack_b8;
              fStack_43c = fStack_b4;
              fStack_438 = fStack_b0;
              uStack_420 = (longlong *)
                           CONCAT44(fStack_b4 + _DAT_145ded55c * -1000.0,
                                    fStack_b8 + _DAT_145ded558 * -1000.0);
              uStack_418 = CONCAT44(uStack_418._4_4_,fStack_b0 + _DAT_145ded560 * -1000.0);
              uVar9 = (**(code **)(*param_1 + 0x160))(param_1);
              puStack_450 = &uStack_138;
              puStack_458 = &uStack_430;
              FUN_1434d3640(uVar9,&uStack_348,&fStack_440,&uStack_420);
              if ((uStack_2f0 & 0x10000000000) != 0) {
                fStack_440 = uStack_340._4_4_;
                fStack_43c = (float)uStack_338;
                fStack_438 = uStack_338._4_4_;
                (**(code **)(*plVar13 + 0x570))(plVar13,&lStack_3b0,afStack_448);
                fStack_438 = fStack_438 + afStack_448[0] * 2.0;
                puStack_458 = (undefined4 *)((ulonglong)puStack_458 & 0xffffffffffffff00);
                FUN_1433a6c80(plVar13,&fStack_440,0,0);
              }
              if (lStack_d8 != 0) {
                FUN_141ca4720();
              }
              if (lStack_f8 != 0) {
                FUN_141ca4720();
              }
              lVar10 = param_1[0x45];
              if (lVar10 != 0) {
                lVar12 = FUN_141aef960();
                if ((*(int *)(lVar12 + 0x38) <= *(int *)(*(longlong *)(lVar10 + 0x10) + 0x38)) &&
                   (*(longlong *)
                     (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
                     (longlong)*(int *)(lVar12 + 0x38) * 8) == lVar12 + 0x30)) {
                  iVar8 = *(int *)(lVar10 + 0xc);
                  if (iVar8 < _DAT_1461958d4) {
                    uVar18 = iVar8 >> 0x1f & 0xffff;
                    uVar7 = iVar8 + uVar18;
                    lVar12 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                             (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
                  }
                  else {
                    lVar12 = 0;
                  }
                  if ((*(uint *)(lVar12 + 8) >> 0x1d & 1) == 0) {
                    *(longlong **)(lVar10 + 0x450) = plVar13;
                    func_0x0001438267b0(plVar13,lVar10);
                  }
                }
              }
              param_1[0xfa] = (longlong)plVar13;
              FUN_141ae0f80(param_1);
              goto LAB_14176b67f;
            }
          }
        }
        else {
          iVar8 = *(int *)((longlong)plVar13 + 0xc);
          if (iVar8 < _DAT_1461958d4) {
            uVar18 = iVar8 >> 0x1f & 0xffff;
            uVar7 = iVar8 + uVar18;
            lVar10 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                     (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
          }
          else {
            lVar10 = 0;
          }
          if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) != 0) goto LAB_14176b2e6;
          (**(code **)(*plVar13 + 0x450))(plVar13,param_1);
          FUN_143585320(param_1,param_1[0xfa]);
          plVar13 = (longlong *)param_1[0xfa];
          uStack_420 = (longlong *)0x0;
          uStack_418 = 0;
          uVar9 = FUN_141c30450();
          uVar14 = (**(code **)(*param_1 + 0x160))(param_1);
          FUN_14361bdd0(uVar14,uVar9,&uStack_420);
          plVar19 = uStack_420 + (int)uStack_418;
          for (plVar22 = uStack_420; plVar22 != plVar19; plVar22 = plVar22 + 1) {
            lVar10 = *plVar22;
            if (lVar10 != 0) {
              lVar12 = FUN_141c30450();
              if (((*(int *)(lVar12 + 0x38) <= *(int *)(*(longlong *)(lVar10 + 0x10) + 0x38)) &&
                  (*(longlong *)
                    (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
                    (longlong)*(int *)(lVar12 + 0x38) * 8) == lVar12 + 0x30)) &&
                 (fVar25 = (float)FUN_1416042d0(lVar10), 0.0 < fVar25)) {
                FUN_141ae0e40(param_1,lVar10,fVar25);
              }
            }
          }
          FUN_141ae0f80(param_1);
          if (uStack_420 != (longlong *)0x0) {
            FUN_141ca4720();
          }
          if (plVar13 != (longlong *)0x0) {
LAB_14176b67f:
            iVar8 = *(int *)((longlong)plVar13 + 0xc);
            if (iVar8 < _DAT_1461958d4) {
              uVar18 = iVar8 >> 0x1f & 0xffff;
              uVar7 = iVar8 + uVar18;
              lVar10 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                       (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
            }
            else {
              lVar10 = 0;
            }
            if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) {
              func_0x0001438b2a90(param_1[0x45],0);
            }
          }
        }
        plStack_3a8 = (longlong *)0x0;
        uStack_3a0 = 0;
        uVar9 = FUN_141bace60();
        uVar14 = (**(code **)(*param_1 + 0x160))(param_1);
        FUN_14361bdd0(uVar14,uVar9,&plStack_3a8);
        plVar13 = plStack_3a8 + (int)uStack_3a0;
        for (plVar19 = plStack_3a8; plVar19 != plVar13; plVar19 = plVar19 + 1) {
          plVar22 = (longlong *)*plVar19;
          if (plVar22 != (longlong *)0x0) {
            lVar10 = FUN_141bace60();
            if ((*(int *)(lVar10 + 0x38) <= *(int *)(plVar22[2] + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(plVar22[2] + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8) ==
                lVar10 + 0x30)) {
              (**(code **)(*plVar22 + 0x7b0))(plVar22,param_1);
            }
          }
        }
        if (param_1[0xfa] != 0) {
          lVar12 = func_0x0001443f746c(&UNK_144bc1e20,&UNK_14457b294);
          lVar10 = 0;
          while (lVar12 != 0) {
            lVar16 = func_0x0001443f746c(lVar12 + 2,&UNK_14457b294);
            lVar10 = lVar12;
            lVar12 = lVar16;
          }
          FUN_141d7e0a0(&puStack_428,lVar10 + 4,1);
          puVar15 = puStack_428;
          lVar10 = *(longlong *)(param_1[0xfa] + 0x7c0);
          plVar13 = (longlong *)(lVar10 + 0x6f0);
          FUN_141f88ac0(&uStack_3c0,0);
          uStack_3b8 = (undefined8 *)0x0;
          FUN_141f88ac0(&uStack_3c0,param_1);
          uStack_3b8 = puVar15;
          cVar6 = func_0x000141d81700((ulonglong)puVar15 & 0xffffffff,0);
          if ((uStack_3b8._4_4_ != 0 || cVar6 == '\0') &&
             (lVar12 = func_0x000141f8b2c0(&uStack_3c0), lVar12 != 0)) {
            func_0x000141f6db10(lVar12,uStack_3b8);
          }
          FUN_1415283a0(plVar13);
          iVar8 = *(int *)(lVar10 + 0x6f8);
          *(int *)(lVar10 + 0x6f8) = iVar8 + 1;
          if (*(int *)(lVar10 + 0x6fc) < iVar8 + 1) {
            FUN_140813630(plVar13,iVar8);
          }
          puVar17 = (undefined4 *)((longlong)iVar8 * 0x10 + *plVar13);
          *puVar17 = uStack_3c0;
          puVar17[1] = uStack_3bc;
          puVar17[2] = (undefined4)uStack_3b8;
          puVar17[3] = uStack_3b8._4_4_;
          *(undefined1 *)(*(longlong *)(param_1[0xfa] + 0x788) + 0x660) =
               *(undefined1 *)(lVar11 + 0x5ed);
        }
        if (plStack_3a8 != (longlong *)0x0) {
          FUN_141ca4720(plStack_3a8);
        }
        plVar13 = plStack_370;
        if (puStack_1f8 != (undefined *)0x0) {
          plVar13 = &uStack_1d8;
          if (plStack_1e8 != (longlong *)0x0) {
            plVar13 = plStack_1e8;
          }
          (**(code **)(*plVar13 + 0x10))();
          plVar13 = plStack_370;
        }
      }
      else {
        iVar8 = *(int *)(lVar10 + 0xc);
        if (iVar8 < _DAT_1461958d4) {
          uVar18 = iVar8 >> 0x1f & 0xffff;
          uVar7 = iVar8 + uVar18;
          lVar12 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                   (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
        }
        else {
          lVar12 = 0;
        }
        if (((*(uint *)(lVar12 + 8) >> 0x1d & 1) != 0) ||
           (plVar13 = plStack_370, param_1[0x4a] != lVar10)) goto LAB_14176ac9f;
      }
    }
joined_r0x00014176b8ab:
    if (plVar13 != (longlong *)0x0) {
      LOCK();
      plVar19 = plVar13 + 1;
      lVar10 = *plVar19;
      *(int *)plVar19 = (int)*plVar19 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        (**(code **)*plVar13)(plVar13);
        LOCK();
        piVar1 = (int *)((longlong)plVar13 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar13 + 8))(plVar13,1);
        }
      }
    }
    goto LAB_14176b8e1;
  }
  uStack_168 = 0;
  lStack_160 = (ulonglong)uRam00000001460a1fbc << 0x20;
  uStack_148 = _DAT_1460a1fb0 & _DAT_1460a1fc0;
  uStack_144 = uRam00000001460a1fb4 & uRam00000001460a1fc4;
  uStack_140 = uRam00000001460a1fb8 & uRam00000001460a1fc8;
  uStack_13c = uRam00000001460a1fbc & uRam00000001460a1fcc;
  fStack_158 = 0.0;
  fStack_154 = 0.0;
  fStack_150 = 1000.0;
  uStack_14c = 0;
  func_0x000143a54c00(&uStack_1a8);
  uStack_180 = CONCAT71(uStack_180._1_7_,1);
  if ((param_1[0xc9] == 0) || (lVar11 = FUN_141b9e190(), lVar11 == 0)) {
LAB_14176a911:
    lVar12 = 0;
  }
  else {
    lVar12 = param_1[0xc9];
    if ((*(int *)(lVar12 + 0x38) < *(int *)(lVar11 + 0x38)) ||
       (*(longlong *)(*(longlong *)(lVar12 + 0x30) + (longlong)*(int *)(lVar11 + 0x38) * 8) !=
        lVar11 + 0x30)) goto LAB_14176a911;
  }
  uVar9 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar11 = FUN_1436eb180(uVar9,lVar12,&uStack_168,&uStack_1a8);
  if (lVar11 != 0) {
    iVar8 = *(int *)(lVar11 + 0xc);
    if (iVar8 < _DAT_1461958d4) {
      uVar18 = iVar8 >> 0x1f & 0xffff;
      uVar7 = iVar8 + uVar18;
      lVar12 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
               (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
    }
    else {
      lVar12 = 0;
    }
    if ((*(uint *)(lVar12 + 8) >> 0x1d & 1) == 0) {
      FUN_143585320(param_1,lVar11);
      FUN_141b9e290(lVar11);
    }
  }
  lVar11 = func_0x000141445db0(param_1);
  cVar6 = *(char *)(lVar11 + 0x1f2);
  lVar11 = FUN_1414454e0(param_1);
  if (((cVar6 == '\0') && (0 < *(int *)(*(longlong *)(lVar11 + 0x88) + 0x30))) &&
     (lVar11 = param_1[0xd0], lVar11 != 0)) {
    iVar8 = *(int *)(lVar11 + 0xc);
    if (iVar8 < _DAT_1461958d4) {
      uVar18 = iVar8 >> 0x1f & 0xffff;
      uVar7 = iVar8 + uVar18;
      lVar10 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
               (longlong)(int)((uVar7 & 0xffff) - uVar18) * 0x18;
    }
    if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) {
      afStack_448[0] = 1.4013e-44;
      FUN_140be68a0(lVar11 + 0x628,afStack_448);
    }
  }
LAB_14176b8e1:
  if (plStack_3e0 != (longlong *)0x0) {
    FUN_141ca4720();
  }
  FUN_1443f1b00(uStack_58 ^ (ulonglong)auStack_478);
  return;
}


