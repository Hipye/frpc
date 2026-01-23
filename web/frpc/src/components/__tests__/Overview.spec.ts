import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import Overview from '../Overview.vue'
import { defineComponent } from 'vue'

describe('Overview.vue', () => {
  beforeEach(() => {
    global.fetch = vi.fn()
  })

  it('fetches data on activation and renders correctly', async () => {
    const mockData = {
      tcp: [
        {
          name: 'test-proxy',
          type: 'tcp',
          local_addr: '127.0.0.1:80',
          remote_addr: '0.0.0.0:8080',
          status: 'running',
          plugin: '',
          err: '',
        },
      ],
    }

    global.fetch = vi.fn().mockResolvedValue({
      json: () => Promise.resolve(mockData),
      ok: true,
    })

    // Wrap in KeepAlive to trigger onActivated
    const Wrapper = defineComponent({
      components: { Overview },
      template: '<keep-alive><Overview /></keep-alive>',
    })

    const wrapper = mount(Wrapper, {
      global: {
        stubs: {
          ElTooltip: {
            template:
              '<div class="el-tooltip-stub" :data-content="content"><slot /></div>',
            props: ['content'],
          },
          ElIcon: true,
          ElButton: true,
          ElEmpty: true,
          Odometer: true,
          Check: true,
          Warning: true,
          CircleCheck: true,
          Refresh: true,
          Right: true,
        },
      },
    })

    await flushPromises()

    expect(global.fetch).toHaveBeenCalledWith('/api/status', {
      credentials: 'include',
    })
    expect(wrapper.text()).toContain('test-proxy')
    expect(wrapper.text()).toContain('127.0.0.1:80')
    expect(wrapper.text()).toContain('0.0.0.0:8080')
  })

  it('handles long proxy names with tooltip', async () => {
    const longName =
      'very-long-proxy-name-that-should-be-truncated-in-the-ui-display'
    const mockData = {
      tcp: [
        {
          name: longName,
          type: 'tcp',
          local_addr: '127.0.0.1:80',
          remote_addr: '0.0.0.0:8080',
          status: 'running',
          plugin: '',
          err: '',
        },
      ],
    }

    global.fetch = vi.fn().mockResolvedValue({
      json: () => Promise.resolve(mockData),
      ok: true,
    })

    const Wrapper = defineComponent({
      components: { Overview },
      template: '<keep-alive><Overview /></keep-alive>',
    })

    const wrapper = mount(Wrapper, {
      global: {
        stubs: {
          ElTooltip: {
            template:
              '<div class="el-tooltip-stub" :data-content="content"><slot /></div>',
            props: ['content'],
          },
          ElIcon: true,
          ElButton: true,
          ElEmpty: true,
          Odometer: true,
          Check: true,
          Warning: true,
          CircleCheck: true,
          Refresh: true,
          Right: true,
        },
      },
    })

    await flushPromises()

    const tooltipStub = wrapper.find('.el-tooltip-stub')
    expect(tooltipStub.exists()).toBe(true)
    expect(tooltipStub.attributes('data-content')).toBe(longName)

    const nameEl = wrapper.find('.proxy-name')
    expect(nameEl.text()).toBe(longName)
  })
})
