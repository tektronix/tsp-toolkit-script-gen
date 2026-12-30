import { BiasChannel } from '../chan_data/biasChannel';
import { StepChannel } from '../chan_data/stepChannel';
import { SweepChannel } from '../chan_data/sweepChannel';
import { Device } from '../device_data/device';
import {
  IBiasChannel,
  IDevice,
  IGlobalParameters,
  IStepChannel,
  ISweepChannel,
  ISweepConfig,
} from '../interface';
import { StatusMsg } from './statusMsg';
import { StepGlobalParameters, SweepGlobalParameters } from './stepSweepConfig';
import { SweepTimingConfig } from './SweepTimingConfig';

export class GlobalParameters {
  sweep_timing_config: SweepTimingConfig;
  line_frequency: number;
  overhead_time: number;

  constructor(data: IGlobalParameters) {
    this.sweep_timing_config = new SweepTimingConfig(data.sweep_timing_config);
    this.line_frequency = data.line_frequency;
    this.overhead_time = data.overhead_time;
  }

  toJSON() {
    return {
      sweep_timing_config: this.sweep_timing_config.toJSON(),
      line_frequency: this.line_frequency,
      overhead_time: this.overhead_time,
    };
  }
}

export class SweepConfig {
  global_parameters: GlobalParameters;
  bias_channels: BiasChannel[];
  step_channels: StepChannel[];
  sweep_channels: SweepChannel[];
  step_global_parameters: StepGlobalParameters;
  sweep_global_parameters: SweepGlobalParameters;
  device_list: Device[];
  status_msg?: StatusMsg;
  active_statuses: StatusMsg[];

  constructor(data: ISweepConfig) {
    this.global_parameters = new GlobalParameters(data.global_parameters);
    this.bias_channels = data.bias_channels.map(
      (channel: IBiasChannel) => new BiasChannel(channel)
    );
    this.step_channels = data.step_channels.map(
      (channel: IStepChannel) => new StepChannel(channel)
    );
    this.sweep_channels = data.sweep_channels.map(
      (channel: ISweepChannel) => new SweepChannel(channel)
    );
    this.step_global_parameters = new StepGlobalParameters(
      data.step_global_parameters
    );
    this.sweep_global_parameters = new SweepGlobalParameters(
      data.sweep_global_parameters
    );
    this.device_list = data.device_list.map(
      (device: IDevice) => new Device(device)
    );
    this.status_msg = data.status_msg
      ? new StatusMsg(data.status_msg)
      : undefined;
    this.active_statuses = (data.active_statuses ?? []).map(
      (status) => new StatusMsg(status)
    );
  }

  toJSON() {
    return {
      global_parameters: this.global_parameters.toJSON(),
      bias_channels: this.bias_channels.map((channel) => channel.toJSON()),
      step_channels: this.step_channels.map((channel) => channel.toJSON()),
      sweep_channels: this.sweep_channels.map((channel) => channel.toJSON()),
      step_global_parameters: this.step_global_parameters.toJSON(),
      sweep_global_parameters: this.sweep_global_parameters.toJSON(),
      device_list: this.device_list.map((device) => device.toJSON()),
    };
  }
}
